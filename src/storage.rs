use crate::protocol::Reading;
use rusqlite::{Connection, Result, params};
use serde::Serialize;
use std::{collections::VecDeque, path::Path, time::SystemTime};

const HISTORY_LIMIT: usize = 120;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Sample {
    pub recorded_at_ms: i64,
    pub input_voltage: f64,
    pub output_voltage: f64,
    pub output_frequency: f64,
    pub temperature: f64,
    pub battery_indicator: Option<f64>,
    pub on_battery: Option<bool>,
    pub load_percent: Option<f64>,
}

impl Sample {
    pub fn now(reading: Reading) -> Self {
        let elapsed = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
        Self {
            recorded_at_ms: elapsed.as_millis() as i64,
            input_voltage: reading.input_voltage(),
            output_voltage: reading.output_voltage(),
            output_frequency: reading.output_frequency(),
            temperature: reading.temperature(),
            battery_indicator: Some(reading.battery_indicator()),
            on_battery: Some(reading.on_battery()),
            load_percent: Some(reading.load_percent()),
        }
    }
}

pub type History = VecDeque<Sample>;

pub struct Storage(Connection);

#[derive(Clone, Debug, Serialize)]
pub struct Outage {
    pub started_at_ms: i64,
    pub ended_at_ms: Option<i64>,
    pub uncertain: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct OutageSummary {
    pub count: i64,
    pub total_ms: i64,
    pub longest_ms: i64,
    pub uncertain_count: i64,
}

impl Storage {
    pub fn open(path: &Path) -> Result<Self> {
        let mut store = Self(Connection::open(path)?);
        store.0.execute_batch(
            "CREATE TABLE IF NOT EXISTS measurements (
                id INTEGER PRIMARY KEY,
                recorded_at_ms INTEGER NOT NULL,
                input_voltage REAL NOT NULL,
                output_voltage REAL NOT NULL,
                output_frequency REAL NOT NULL,
                temperature REAL NOT NULL
            );",
        )?;
        let transaction = store
            .0
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let columns: Vec<String> = {
            let mut query = transaction.prepare("PRAGMA table_info(measurements)")?;
            let rows = query.query_map([], |row| row.get(1))?;
            rows.collect::<Result<_>>()?
        };
        if !columns.iter().any(|name| name == "battery_indicator") {
            transaction.execute(
                "ALTER TABLE measurements ADD COLUMN battery_indicator REAL",
                [],
            )?;
        }
        if !columns.iter().any(|name| name == "on_battery") {
            transaction.execute("ALTER TABLE measurements ADD COLUMN on_battery INTEGER", [])?;
        }
        if !columns.iter().any(|name| name == "load_percent") {
            transaction.execute("ALTER TABLE measurements ADD COLUMN load_percent REAL", [])?;
        }
        transaction.execute_batch(
            "CREATE TABLE IF NOT EXISTS outages (
            id INTEGER PRIMARY KEY, started_at_ms INTEGER NOT NULL,
            ended_at_ms INTEGER, uncertain INTEGER NOT NULL DEFAULT 0
        ); UPDATE outages SET uncertain = 1 WHERE ended_at_ms IS NULL;",
        )?;
        transaction.commit()?;
        Ok(store)
    }

    #[cfg(test)]
    pub fn insert(&self, sample: &Sample) -> Result<()> {
        self.0.execute(
            "INSERT INTO measurements
                (recorded_at_ms, input_voltage, output_voltage, output_frequency, temperature, battery_indicator, on_battery, load_percent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                sample.recorded_at_ms,
                sample.input_voltage,
                sample.output_voltage,
                sample.output_frequency,
                sample.temperature,
                sample.battery_indicator,
                sample.on_battery,
                sample.load_percent
            ],
        )?;
        Ok(())
    }

    pub fn record(&mut self, sample: &Sample, previous: Option<bool>) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO measurements (recorded_at_ms, input_voltage, output_voltage, output_frequency, temperature, battery_indicator, on_battery, load_percent) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![sample.recorded_at_ms, sample.input_voltage, sample.output_voltage, sample.output_frequency, sample.temperature, sample.battery_indicator, sample.on_battery, sample.load_percent],
        )?;
        if let Some(on_battery) = sample.on_battery {
            let open: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM outages WHERE ended_at_ms IS NULL)",
                [],
                |row| row.get(0),
            )?;
            if on_battery && !open {
                tx.execute(
                    "INSERT INTO outages (started_at_ms, uncertain) VALUES (?1, ?2)",
                    params![sample.recorded_at_ms, previous != Some(false)],
                )?;
            } else if !on_battery && open {
                tx.execute("UPDATE outages SET ended_at_ms = ?1, uncertain = CASE WHEN ?2 THEN 1 ELSE uncertain END WHERE ended_at_ms IS NULL", params![sample.recorded_at_ms, previous != Some(true)])?;
            }
        }
        tx.commit()
    }

    pub fn mark_gap(&self) -> Result<()> {
        self.0.execute(
            "UPDATE outages SET uncertain = 1 WHERE ended_at_ms IS NULL",
            [],
        )?;
        Ok(())
    }

    pub fn outages(&self) -> Result<Vec<Outage>> {
        let mut query = self.0.prepare(
            "SELECT started_at_ms, ended_at_ms, uncertain FROM outages ORDER BY id DESC LIMIT 50",
        )?;
        query
            .query_map([], |row| {
                Ok(Outage {
                    started_at_ms: row.get(0)?,
                    ended_at_ms: row.get(1)?,
                    uncertain: row.get(2)?,
                })
            })?
            .collect()
    }

    pub fn outage_summary(&self, since_ms: i64, now_ms: i64) -> Result<OutageSummary> {
        self.0.query_row(
            "SELECT COUNT(*),
                COALESCE(SUM(CASE WHEN uncertain = 0 THEN MAX(0, MIN(COALESCE(ended_at_ms, ?2), ?2) - MAX(started_at_ms, ?1)) ELSE 0 END), 0),
                COALESCE(MAX(CASE WHEN uncertain = 0 THEN MAX(0, MIN(COALESCE(ended_at_ms, ?2), ?2) - MAX(started_at_ms, ?1)) ELSE 0 END), 0),
                COALESCE(SUM(uncertain), 0)
             FROM outages WHERE started_at_ms <= ?2 AND (ended_at_ms IS NULL OR ended_at_ms >= ?1)",
            params![since_ms, now_ms],
            |row| Ok(OutageSummary { count: row.get(0)?, total_ms: row.get(1)?, longest_ms: row.get(2)?, uncertain_count: row.get(3)? }),
        )
    }

    pub fn recent(&self) -> Result<History> {
        let mut query = self.0.prepare(
            "SELECT recorded_at_ms, input_voltage, output_voltage, output_frequency, temperature, battery_indicator, on_battery, load_percent
             FROM measurements ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = query.query_map([HISTORY_LIMIT as i64], |row| {
            Ok(Sample {
                recorded_at_ms: row.get(0)?,
                input_voltage: row.get(1)?,
                output_voltage: row.get(2)?,
                output_frequency: row.get(3)?,
                temperature: row.get(4)?,
                battery_indicator: row.get(5)?,
                on_battery: row.get(6)?,
                load_percent: row.get(7)?,
            })
        })?;
        let mut history = History::new();
        for row in rows {
            history.push_front(row?);
        }
        Ok(history)
    }

    pub fn export_csv(path: &Path) -> Result<String> {
        use std::fmt::Write;
        let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut csv = String::from(
            "horario_unix_ms,tensao_entrada_v,tensao_saida_v,frequencia_saida_hz,temperatura_c,indicacao_bateria_percentual,em_bateria,carga_saida_percentual\n",
        );
        let mut query = db.prepare(
            "SELECT recorded_at_ms, input_voltage, output_voltage, output_frequency, temperature, battery_indicator, on_battery, load_percent FROM measurements ORDER BY id"
        )?;
        let mut rows = query.query([])?;
        while let Some(row) = rows.next()? {
            let optional = |value: Option<f64>| value.map(|v| v.to_string()).unwrap_or_default();
            let battery: Option<bool> = row.get(6)?;
            let _ = writeln!(
                csv,
                "{},{},{},{},{},{},{},{}",
                row.get::<_, i64>(0)?,
                row.get::<_, f64>(1)?,
                row.get::<_, f64>(2)?,
                row.get::<_, f64>(3)?,
                row.get::<_, f64>(4)?,
                optional(row.get(5)?),
                battery.map(|v| if v { "1" } else { "0" }).unwrap_or(""),
                optional(row.get(7)?)
            );
        }
        Ok(csv)
    }
}

pub fn append_sample(history: &mut History, sample: Sample) {
    if history.len() >= HISTORY_LIMIT {
        history.pop_front();
    }
    history.push_back(sample);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_outages_and_marks_monitoring_gaps() {
        let mut db = Storage::open(Path::new(":memory:")).unwrap();
        let mut sample = Sample {
            recorded_at_ms: 1000,
            input_voltage: 120.0,
            output_voltage: 115.0,
            output_frequency: 60.0,
            temperature: 29.0,
            battery_indicator: Some(100.0),
            on_battery: Some(false),
            load_percent: Some(10.0),
        };
        db.record(&sample, None).unwrap();
        sample.on_battery = Some(true);
        sample.recorded_at_ms = 2000;
        db.record(&sample, Some(false)).unwrap();
        sample.recorded_at_ms = 3000;
        db.record(&sample, Some(true)).unwrap();
        db.mark_gap().unwrap();
        sample.on_battery = Some(false);
        sample.recorded_at_ms = 5000;
        db.record(&sample, None).unwrap();
        let events = db.outages().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].started_at_ms, 2000);
        assert_eq!(events[0].ended_at_ms, Some(5000));
        assert!(events[0].uncertain);
    }

    #[test]
    fn summary_includes_all_events_and_excludes_uncertain_duration() {
        let db = Storage::open(Path::new(":memory:")).unwrap();
        db.0.execute_batch("INSERT INTO outages(started_at_ms, ended_at_ms, uncertain) VALUES (1000, 5000, 0), (2000, 4000, 1), (9000, NULL, 0);").unwrap();
        let summary = db.outage_summary(3000, 10000).unwrap();
        assert_eq!(summary.count, 3);
        assert_eq!(summary.total_ms, 3000);
        assert_eq!(summary.longest_ms, 2000);
        assert_eq!(summary.uncertain_count, 1);
    }

    #[test]
    fn upgrades_an_existing_history_and_preserves_old_readings() {
        let path =
            std::env::temp_dir().join(format!("sms-ups-migration-{}.sqlite3", std::process::id()));
        let connection = Connection::open(&path).unwrap();
        connection.execute_batch(
            "CREATE TABLE measurements (id INTEGER PRIMARY KEY, recorded_at_ms INTEGER NOT NULL,
             input_voltage REAL NOT NULL, output_voltage REAL NOT NULL,
             output_frequency REAL NOT NULL, temperature REAL NOT NULL);
             INSERT INTO measurements VALUES (1, 123, 120, 115, 60, 30);",
        ).unwrap();
        drop(connection);
        let db = Storage::open(&path).unwrap();
        let mut old = db.recent().unwrap().pop_front().unwrap();
        assert_eq!(old.recorded_at_ms, 123);
        assert_eq!(old.battery_indicator, None);
        assert_eq!(old.on_battery, None);
        old.recorded_at_ms = 124;
        old.battery_indicator = Some(70.0);
        old.on_battery = Some(true);
        db.insert(&old).unwrap();
        drop(db);
        let csv = Storage::export_csv(&path).unwrap();
        assert!(csv.contains("123,120,115,60,30,,,"));
        assert!(csv.contains("124,120,115,60,30,70,1,"));
        let db = Storage::open(&path).unwrap();
        assert_eq!(db.recent().unwrap().back().unwrap(), &old);
        drop(db);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn keeps_the_latest_samples_in_display_order() {
        let db = Storage::open(Path::new(":memory:")).unwrap();
        let mut history = History::new();
        for time in 0..123 {
            let sample = Sample {
                recorded_at_ms: time,
                input_voltage: 123.0,
                output_voltage: 112.0,
                output_frequency: 60.0,
                temperature: 29.0,
                battery_indicator: None,
                on_battery: None,
                load_percent: None,
            };
            db.insert(&sample).unwrap();
            append_sample(&mut history, sample);
        }
        assert_eq!(db.recent().unwrap(), history);
        assert_eq!(history.len(), HISTORY_LIMIT);
        assert_eq!(history.front().unwrap().recorded_at_ms, 3);
        assert_eq!(history.back().unwrap().recorded_at_ms, 122);
    }
}

use crate::{
    storage::{History, Outage, OutageSummary, Sample, Storage, append_sample},
    transport::Cypress,
};
use axum::{Json, Router, extract::State, http::header, response::Html, routing::get};
use serde::Serialize;
use std::{
    net::Ipv4Addr,
    path::Path,
    sync::{Arc, RwLock, mpsc},
    time::{Duration, SystemTime},
};

#[derive(Serialize, Clone)]
#[serde(tag = "status", rename_all = "snake_case")]
enum ConnectionStatus {
    Waiting,
    Live,
    Unavailable { detail: String },
}

#[derive(Serialize, Clone)]
struct Snapshot {
    connection: ConnectionStatus,
    measurements: History,
    outages: Vec<Outage>,
    summary: Vec<OutageSummary>,
}

type SharedSnapshot = Arc<RwLock<Snapshot>>;

pub async fn serve(port: u16, db: &Path, interval: Duration) -> Result<(), String> {
    let storage = Storage::open(db)
        .map_err(|error| format!("falha ao abrir o histórico em {} ({error})", db.display()))?;
    let measurements = storage
        .recent()
        .map_err(|error| format!("falha ao carregar o histórico ({error})"))?;
    let outages = storage
        .outages()
        .map_err(|error| format!("falha ao carregar interrupções ({error})"))?;
    let summary = summaries(&storage)?;
    let snapshot = Arc::new(RwLock::new(Snapshot {
        connection: ConnectionStatus::Waiting,
        measurements,
        outages,
        summary,
    }));
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|error| format!("falha ao abrir o painel em 127.0.0.1:{port} ({error})"))?;
    let (stop, shutdown) = mpsc::channel();
    let worker_state = Arc::clone(&snapshot);
    let worker =
        tokio::task::spawn_blocking(move || collect(storage, worker_state, interval, shutdown));
    let export_path = db.to_path_buf();

    let app = Router::new()
        .route("/", get(|| async { Html(include_str!("web/index.html")) }))
        .route(
            "/panel.css",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
                    include_str!("web/panel.css"),
                )
            }),
        )
        .route(
            "/panel.js",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
                    include_str!("web/panel.js"),
                )
            }),
        )
        .route("/api/measurements", get(measurements_json))
        .route(
            "/api/export.csv",
            get(move || {
                let path = export_path.clone();
                async move {
                    match tokio::task::spawn_blocking(move || Storage::export_csv(&path)).await {
                        Ok(Ok(csv)) => (
                            axum::http::StatusCode::OK,
                            [
                                (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                                (
                                    header::CONTENT_DISPOSITION,
                                    "attachment; filename=\"medicoes.csv\"",
                                ),
                            ],
                            csv,
                        ),
                        _ => (
                            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                            [
                                (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
                                (header::CONTENT_DISPOSITION, "inline"),
                            ],
                            "Não foi possível exportar o histórico.".to_string(),
                        ),
                    }
                }
            }),
        )
        .with_state(snapshot);

    println!("Painel local em http://127.0.0.1:{port}");
    println!("Histórico em {}", db.display());
    let result = axum::serve(listener, app)
        .with_graceful_shutdown(async {
            if let Err(error) = tokio::signal::ctrl_c().await {
                eprintln!("Falha ao aguardar Ctrl+C: {error}");
            }
        })
        .await;
    drop(stop);
    worker
        .await
        .map_err(|error| format!("o coletor foi interrompido ({error})"))?;
    result.map_err(|error| format!("falha no servidor local ({error})"))
}

async fn measurements_json(
    State(state): State<SharedSnapshot>,
) -> impl axum::response::IntoResponse {
    let snapshot = state.read().expect("estado compartilhado").clone();
    ([(header::CACHE_CONTROL, "no-store")], Json(snapshot))
}

fn collect(
    mut storage: Storage,
    state: SharedSnapshot,
    interval: Duration,
    shutdown: mpsc::Receiver<()>,
) {
    let mut transport = None;
    let mut previous = None;
    loop {
        let result = poll(&mut transport).and_then(|sample| {
            storage
                .record(&sample, previous)
                .map_err(|error| format!("falha ao salvar o histórico ({error})"))?;
            let outages = storage
                .outages()
                .map_err(|error| format!("falha ao carregar interrupções ({error})"))?;
            let summary = summaries(&storage)?;
            Ok((sample, outages, summary))
        });

        {
            let mut snapshot = state.write().expect("estado compartilhado");
            match result {
                Ok((sample, outages, summary)) => {
                    previous = sample.on_battery;
                    append_sample(&mut snapshot.measurements, sample);
                    snapshot.outages = outages;
                    snapshot.summary = summary;
                    snapshot.connection = ConnectionStatus::Live;
                }
                Err(detail) => {
                    previous = None;
                    if let Err(error) = storage.mark_gap() {
                        eprintln!("Falha ao registrar lacuna de comunicação: {error}");
                    }
                    snapshot.connection = ConnectionStatus::Unavailable { detail };
                }
            }
        }

        if !matches!(
            shutdown.recv_timeout(interval),
            Err(mpsc::RecvTimeoutError::Timeout)
        ) {
            break;
        }
    }
}

fn summaries(storage: &Storage) -> Result<Vec<OutageSummary>, String> {
    let now = SystemTime::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_millis() as i64;
    [1_i64, 7, 30]
        .into_iter()
        .map(|days| {
            storage
                .outage_summary(now - days * 86_400_000, now)
                .map_err(|error| format!("falha ao resumir interrupções ({error})"))
        })
        .collect()
}

fn poll(transport: &mut Option<Cypress>) -> Result<Sample, String> {
    if transport.is_none() {
        *transport = Some(Cypress::open()?);
    }
    match transport.as_ref().expect("transporte aberto").read(false) {
        Ok(reading) => Ok(Sample::now(reading)),
        Err(error) => {
            *transport = None;
            Err(error)
        }
    }
}

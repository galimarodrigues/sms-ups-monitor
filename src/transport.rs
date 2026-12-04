use crate::protocol::{Reading, STATUS_QUERY, STATUS_SIZE, parse_status};
use hidapi::{BusType, DeviceInfo, HidApi, HidDevice};
use std::time::{Duration, Instant};

const VENDOR_ID: u16 = 0x04b4;
const PRODUCT_ID: u16 = 0x5500;
const USAGE_PAGE: u16 = 0xffa0;
const USAGE: u16 = 1;
const REPORT_SIZE: usize = 8;
const DTR_RTS: u8 = 0x30;
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(2);

// Descriptor observado neste conversor, com relatórios sem numeração.
const REPORT_DESCRIPTOR: &[u8] = &[
    0x06, 0xa0, 0xff, 0x09, 0x01, 0xa1, 0x01, 0x09, 0x01, 0x15, 0x00, 0x26, 0xff, 0x00, 0x75, 0x08,
    0x95, 0x08, 0x81, 0x02, 0x09, 0x02, 0x75, 0x08, 0x95, 0x08, 0x91, 0x02, 0x09, 0x03, 0x75, 0x08,
    0x95, 0x05, 0xb1, 0x02, 0xc0,
];

fn api() -> Result<HidApi, String> {
    HidApi::new().map_err(|error| format!("falha ao iniciar o HIDAPI ({error})"))
}

fn find_device(api: &HidApi) -> Result<&DeviceInfo, String> {
    let mut matches = api.device_list().filter(|info| {
        info.vendor_id() == VENDOR_ID
            && info.product_id() == PRODUCT_ID
            && info.usage_page() == USAGE_PAGE
            && info.usage() == USAGE
            && matches!(info.bus_type(), BusType::Usb)
    });
    let info = matches
        .next()
        .ok_or_else(|| "interface Cypress 04b4:5500 não encontrada".to_string())?;
    if matches.next().is_some() {
        return Err("mais de uma interface Cypress compatível está conectada".into());
    }
    Ok(info)
}

pub fn probe() -> Result<String, String> {
    let api = api()?;
    let info = find_device(&api)?;
    Ok(format!(
        "{:04x}:{:04x} · {} · USB HID · página {:04x}, uso {:04x}",
        info.vendor_id(),
        info.product_id(),
        info.product_string().unwrap_or("Cypress"),
        info.usage_page(),
        info.usage(),
    ))
}

pub struct Cypress {
    device: HidDevice,
}

impl Cypress {
    pub fn open() -> Result<Self, String> {
        let api = api()?;
        let info = find_device(&api)?;
        let device = info
            .open_device(&api)
            .map_err(|error| format!("falha ao abrir a interface HID ({error})"))?;
        let mut descriptor = [0; 4096];
        let size = device
            .get_report_descriptor(&mut descriptor)
            .map_err(|error| format!("falha ao ler o descritor HID ({error})"))?;
        if &descriptor[..size] != REPORT_DESCRIPTOR {
            return Err("o descritor HID difere do conversor validado para este modelo".into());
        }

        // Regula apenas a UART do conversor para 2400 baud, 8N1.
        // A API HIDAPI espera um byte inicial zero para relatório sem ID.
        let mut feature = [0; 6];
        feature[1..5].copy_from_slice(&2400_u32.to_le_bytes());
        feature[5] = 3;
        device
            .send_feature_report(&feature)
            .map_err(|error| format!("falha ao configurar a UART do conversor ({error})"))?;
        Ok(Self { device })
    }

    pub fn read(&self, trace: bool) -> Result<Reading, String> {
        let mut report = [0; REPORT_SIZE];
        let mut discarded_payload = false;
        for _ in 0..128 {
            let count = self.read_report(&mut report, 0)?;
            if count == 0 {
                discarded_payload = false;
                break;
            }
            discarded_payload |= report[0] & 0x07 != 0;
        }
        if discarded_payload {
            return Err("dados seriais pendentes antes da consulta".into());
        }

        let mut output = [0; REPORT_SIZE + 1];
        output[1] = DTR_RTS | STATUS_QUERY.len() as u8;
        output[2..].copy_from_slice(&STATUS_QUERY);
        let written = self
            .device
            .write(&output)
            .map_err(|error| format!("falha ao enviar a consulta SMS ({error})"))?;
        if written != output.len() {
            return Err(format!("envio HID incompleto ({written} bytes)"));
        }

        receive_status(RESPONSE_TIMEOUT, trace, |buffer, timeout| {
            self.read_report(buffer, timeout)
        })
    }

    fn read_report(&self, buffer: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        self.device
            .read_timeout(buffer, timeout_ms)
            .map_err(|error| format!("falha ao receber o relatório HID ({error})"))
    }
}

fn receive_status(
    timeout: Duration,
    trace: bool,
    mut read_report: impl FnMut(&mut [u8], i32) -> Result<usize, String>,
) -> Result<Reading, String> {
    let deadline = Instant::now() + timeout;
    let mut frame = Vec::with_capacity(STATUS_SIZE);
    let mut report = [0; REPORT_SIZE];
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(format!(
                "tempo de resposta esgotado ({} de {STATUS_SIZE} bytes SMS)",
                frame.len()
            ));
        }
        let count = read_report(&mut report, remaining.as_millis().max(1) as i32)?;
        if count == 0 {
            continue;
        }
        let data = payload(&report[..count])?;
        if trace && !data.is_empty() {
            eprintln!("HID RX {:02x?}", &report[..count]);
        }
        frame.extend_from_slice(data);
        if frame.len() >= STATUS_SIZE {
            return parse_status(&frame).map_err(str::to_owned);
        }
    }
}

fn payload(report: &[u8]) -> Result<&[u8], String> {
    let Some((&header, rest)) = report.split_first() else {
        return Err("relatório HID vazio".into());
    };
    if header & 0x08 != 0 {
        return Err("o conversor sinalizou erro de recepção serial".into());
    }
    rest.get(..usize::from(header & 0x07))
        .ok_or_else(|| "relatório HID truncado".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_cypress_status_and_padding() {
        assert_eq!(payload(&[0x33, 1, 2, 3, 0, 0, 0, 0]).unwrap(), [1, 2, 3]);
        assert!(payload(&[0x30]).unwrap().is_empty());
    }

    #[test]
    fn rejects_short_or_faulted_reports() {
        assert!(payload(&[0x34, 1]).is_err());
        assert!(payload(&[0x38]).is_err());
    }

    #[test]
    fn times_out_without_a_complete_ups_response() {
        let mut first = true;
        let error = receive_status(Duration::from_millis(50), false, |buffer, _| {
            if first {
                first = false;
                buffer[..2].copy_from_slice(&[0xf1, b'=']);
                return Ok(2);
            }
            std::thread::sleep(Duration::from_millis(50));
            Ok(0)
        })
        .unwrap_err();
        assert!(error.contains("tempo de resposta esgotado"));
        assert!(error.contains("1 de 18 bytes"));
    }
}

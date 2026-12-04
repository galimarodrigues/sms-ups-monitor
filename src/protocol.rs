pub const STATUS_SIZE: usize = 18;

// Consulta de medidores do protocolo monofásico. O checksum completa a soma
// dos bytes anteriores até zero módulo 256. CR encerra a mensagem.
pub const STATUS_QUERY: [u8; 7] = [b'Q', 0xff, 0xff, 0xff, 0xff, 0xb3, b'\r'];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    input_decivolts: u16,
    output_decivolts: u16,
    output_decihertz: u16,
    temperature_decicelsius: i16,
    battery_tenths: u16,
    on_battery: bool,
    load_tenths: u16,
}

impl Reading {
    pub fn input_voltage(self) -> f64 {
        f64::from(self.input_decivolts) / 10.0
    }

    pub fn output_voltage(self) -> f64 {
        f64::from(self.output_decivolts) / 10.0
    }

    pub fn output_frequency(self) -> f64 {
        f64::from(self.output_decihertz) / 10.0
    }

    pub fn temperature(self) -> f64 {
        f64::from(self.temperature_decicelsius) / 10.0
    }

    pub fn battery_indicator(self) -> f64 {
        f64::from(self.battery_tenths) / 10.0
    }

    pub fn on_battery(self) -> bool {
        self.on_battery
    }

    pub fn load_percent(self) -> f64 {
        f64::from(self.load_tenths) / 10.0
    }
}

pub fn parse_status(frame: &[u8]) -> Result<Reading, &'static str> {
    let frame: &[u8; STATUS_SIZE] = frame
        .try_into()
        .map_err(|_| "a resposta deve conter 18 bytes")?;
    if !matches!(frame[0], b'<' | b'=' | b'>') || frame[17] != b'\r' {
        return Err("delimitadores inválidos na resposta SMS");
    }
    if frame[..17].iter().copied().fold(0, u8::wrapping_add) != 0 {
        return Err("checksum inválido na resposta SMS");
    }
    Ok(Reading {
        input_decivolts: u16::from_be_bytes([frame[3], frame[4]]),
        output_decivolts: u16::from_be_bytes([frame[5], frame[6]]),
        output_decihertz: u16::from_be_bytes([frame[9], frame[10]]),
        temperature_decicelsius: i16::from_be_bytes([frame[13], frame[14]]),
        battery_tenths: u16::from_be_bytes([frame[11], frame[12]]),
        on_battery: frame[15] & 0x80 != 0,
        load_tenths: u16::from_be_bytes([frame[7], frame[8]]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Quadro sintético para testar a decodificação e a rejeição de corrupção.
    const FRAME: [u8; STATUS_SIZE] = [
        b'=', 0, 0, 0x04, 0xf6, 0x04, 0x7e, 0, 0, 0x02, 0x58, 0, 0, 0x01, 0x59, 0, 0x93, b'\r',
    ];

    #[test]
    fn query_has_a_zero_sum_checksum() {
        assert_eq!(
            STATUS_QUERY[..6].iter().copied().fold(0, u8::wrapping_add),
            0
        );
    }

    #[test]
    fn decodes_measurements_in_network_byte_order() {
        let reading = parse_status(&FRAME).unwrap();
        assert_eq!(reading.input_voltage(), 127.0);
        assert_eq!(reading.output_voltage(), 115.0);
        assert_eq!(reading.output_frequency(), 60.0);
        assert_eq!(reading.temperature(), 34.5);
    }

    #[test]
    fn decodes_capture_from_the_net4_expert() {
        let captured = [
            0x3d, 0x00, 0x00, 0x04, 0xd8, 0x04, 0x60, 0x00, 0x64, 0x02, 0x58, 0x03, 0xe8, 0x01,
            0x22, 0x09, 0xae, 0x0d,
        ];
        let reading = parse_status(&captured).unwrap();
        assert_eq!(reading.input_voltage(), 124.0);
        assert_eq!(reading.output_voltage(), 112.0);
        assert_eq!(reading.output_frequency(), 60.0);
        assert_eq!(reading.temperature(), 29.0);
        assert_eq!(reading.battery_indicator(), 100.0);
        assert!(!reading.on_battery());
    }

    #[test]
    fn decodes_real_power_transition_captures() {
        let battery = [
            0x3d, 0, 0, 0, 0, 0x04, 0x92, 0, 0x5a, 0x02, 0x4e, 0x03, 0xe8, 0x01, 0x36, 0x89, 0xd8,
            0x0d,
        ];
        let restored = [
            0x3d, 0, 0, 0x04, 0xc4, 0x04, 0x60, 0, 0x5a, 0x02, 0x58, 0x02, 0xbc, 0x01, 0x36, 0x09,
            0xe5, 0x0d,
        ];
        let battery = parse_status(&battery).unwrap();
        let restored = parse_status(&restored).unwrap();
        assert!(battery.on_battery());
        assert_eq!(battery.battery_indicator(), 100.0);
        assert!(!restored.on_battery());
        assert_eq!(restored.battery_indicator(), 70.0);
    }

    #[test]
    fn rejects_truncated_or_corrupt_responses() {
        assert!(parse_status(&FRAME[..17]).is_err());
        let mut corrupt = FRAME;
        corrupt[3] ^= 1;
        assert!(parse_status(&corrupt).is_err());
        corrupt[17] = 0;
        assert!(parse_status(&corrupt).is_err());
    }
}

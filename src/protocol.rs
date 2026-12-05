use byteorder::{BigEndian, ByteOrder};
use regex::Regex;
use serde::Serialize;

#[derive(Debug, Serialize, Default, Clone)]
pub struct SensorData {
    pub internal_temperature: Option<f32>,
    pub internal_humidity: Option<f32>,
    pub external_temperature: Option<f32>,
    pub external_humidity: Option<f32>,
}

fn parse_bytes(offset: usize, divisor: f32, bytes: &[u8]) -> Option<f32> {
    if bytes.len() <= offset + 1 {
        return None;
    }
    // Check validity
    if bytes[offset] == 0x4e && bytes[offset + 1] == 0x20 {
        return None;
    }

    let val = BigEndian::read_i16(&bytes[offset..offset + 2]);
    Some(val as f32 / divisor)
}

pub fn parse_hid_data(firmware: &str, bytes: &[u8]) -> (String, SensorData) {
    let mut data = SensorData::default();
    let mut fw = firmware.to_string();

    if firmware.starts_with("TEMPerF1.2")
        || firmware.starts_with("TEMPerF1.4")
        || firmware.starts_with("TEMPer1F1.")
    {
        fw = firmware[..10].to_string();
        data.internal_temperature = parse_bytes(2, 256.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPerGold_V3.1")
        || firmware.starts_with("TEMPerGold_V3.3")
        || firmware.starts_with("TEMPerGold_V3.4")
        || firmware.starts_with("TEMPerGold_V3.5")
    {
        fw = firmware[..15].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPerX_V3.1") || firmware.starts_with("TEMPerX_V3.3") {
        fw = firmware[..12].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        data.internal_humidity = parse_bytes(4, 100.0, bytes);
        data.external_temperature = parse_bytes(10, 100.0, bytes);
        data.external_humidity = parse_bytes(12, 100.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPer2_M12_V1.3") {
        fw = firmware[..16].to_string();
        data.internal_temperature = parse_bytes(2, 256.0, bytes);
        data.external_temperature = parse_bytes(4, 256.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPer2_V3.7") || firmware.starts_with("TEMPer2_V3.9") {
        fw = firmware[..12].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        data.external_temperature = parse_bytes(10, 100.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPerHUM_V3.9") {
        fw = firmware[..14].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        data.external_temperature = parse_bytes(10, 100.0, bytes);
        data.internal_humidity = parse_bytes(4, 100.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPer1F_H1V1.5F") {
        fw = firmware[..16].to_string();
        // Special case SHT20
        // Special case SHT20
        if let Some(raw_t) = parse_bytes(2, 1.0, bytes) {
            let t_int = (raw_t as i32) << 2;
            data.internal_temperature = Some(-46.85 + 175.72 * (t_int as f32) / 65536.0);
        }
        if let Some(raw_h) = parse_bytes(4, 1.0, bytes) {
            let h_int = (raw_h as i32) << 4;
            data.internal_humidity = Some(-6.0 + 125.0 * (h_int as f32) / 65536.0);
        }
        return (fw, data);
    }

    if firmware.starts_with("TEMPer2_V4.1") {
        fw = firmware[..12].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        data.external_temperature = parse_bytes(10, 100.0, bytes);
        return (fw, data);
    }

    if firmware.starts_with("TEMPer1F_V3.9") || firmware.starts_with("TEMPer1F_V4.1") {
        fw = firmware[..13].to_string();
        data.internal_temperature = parse_bytes(2, 100.0, bytes);
        return (fw, data);
    }

    (fw, data)
}

pub fn parse_serial_data(reply: &str) -> SensorData {
    let mut data = SensorData::default();

    // Regex: r'Temp-Inner:(-?[0-9.]+).*, ?(-?[0-9.\-]*)'
    let re_inner = Regex::new(r"Temp-Inner:(-?[0-9.]+).*, ?(-?[0-9.\-]*)").unwrap();
    if let Some(caps) = re_inner.captures(reply) {
        if let Some(m) = caps.get(1) {
            data.internal_temperature = m.as_str().parse().ok();
        }
        if let Some(m) = caps.get(2) {
            data.internal_humidity = m.as_str().parse().ok();
        }
    }

    // Regex: r'Temp-Outer:(-?[0-9.]+).*?, ?(-?[0-9.\-]*)'
    let re_outer = Regex::new(r"Temp-Outer:(-?[0-9.]+).*?, ?(-?[0-9.\-]*)").unwrap();
    if let Some(caps) = re_outer.captures(reply) {
        if let Some(m) = caps.get(1) {
            data.external_temperature = m.as_str().parse().ok();
        }
        if let Some(m) = caps.get(2) {
            data.external_humidity = m.as_str().parse().ok();
        }
    }

    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hid_temper_f14() {
        // 25.5 C = 25.5 * 256 = 6528 = 0x1980
        let bytes = [0x80, 0x02, 0x19, 0x80, 0x00, 0x00, 0x00, 0x00];
        let (fw, data) = parse_hid_data("TEMPerF1.4      ", &bytes);
        assert_eq!(fw, "TEMPerF1.4");
        assert_eq!(data.internal_temperature, Some(25.5));
        assert_eq!(data.internal_humidity, None);
    }

    #[test]
    fn test_parse_hid_temper_gold_negative() {
        // -5.25 C = -525 = 0xfdf3 in i16 big-endian
        let bytes = [0x80, 0x02, 0xfd, 0xf3, 0x00, 0x00, 0x00, 0x00];
        let (fw, data) = parse_hid_data("TEMPerGold_V3.4 ", &bytes);
        assert_eq!(fw, "TEMPerGold_V3.4");
        assert_eq!(data.internal_temperature, Some(-5.25));
    }

    #[test]
    fn test_parse_hid_temper_x_with_disconnected_external() {
        // internal temp: 22.45 C (0x08c5), internal hum: 48.50% (0x12f2)
        // external temp: 0x4e20 (invalid/disconnected), external hum: 0x4e20
        let bytes = [
            0x80, 0x80, 0x08, 0xc5, 0x12, 0xf2, 0x00, 0x00, 0x80, 0x01, 0x4e, 0x20, 0x4e, 0x20,
            0x00, 0x00,
        ];
        let (fw, data) = parse_hid_data("TEMPerX_V3.3    ", &bytes);
        assert_eq!(fw, "TEMPerX_V3.3");
        assert_eq!(data.internal_temperature, Some(22.45));
        assert_eq!(data.internal_humidity, Some(48.5));
        assert_eq!(data.external_temperature, None);
        assert_eq!(data.external_humidity, None);
    }

    #[test]
    fn test_parse_hid_short_buffer() {
        let (fw, data) = parse_hid_data("TEMPer1F_V4.1", &[0x80, 0x02]);
        assert_eq!(fw, "TEMPer1F_V4.1");
        assert_eq!(data.internal_temperature, None);
    }

    #[test]
    fn test_parse_serial_data() {
        let reply = "Temp-Inner:23.45 [C], 51.2 [%RH]\r\nTemp-Outer:-2.10 [C], -\r\n";
        let data = parse_serial_data(reply);
        assert_eq!(data.internal_temperature, Some(23.45));
        assert_eq!(data.internal_humidity, Some(51.2));
        assert_eq!(data.external_temperature, Some(-2.1));
        assert_eq!(data.external_humidity, None);
    }
}

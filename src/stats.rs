
use crate::error::ParserError;
use crate::error::ErrorType;

use std::collections::BTreeMap;

pub struct Status {
    count: u16,
    min: Option<u16>,
    max: Option<u16>,
    sum: u64,
    avg: f64,
    errors: u16,
}

impl Status {
    pub fn new() -> Self {
        Self {
            count: 0,
            min: None,
            max: None,
            sum: 0,
            avg: 0.0,
            errors: 0,
        }
    }

    pub fn update_error(&mut self) {
        self.errors += 1;
    }

    pub fn record(&mut self, data: u16) -> Result<(), ErrorType> {
        self.count += 1;
        self.sum = self.sum.checked_add(u64::from(data)).ok_or(ErrorType::SumOverflow)?;
        self.avg = (self.sum as f64) / (self.count as f64);
        self.min = Some(self.min.map_or(data, |m| m.min(data)));
        self.max = Some(self.max.map_or(data, |m| m.max(data)));
        Ok(())
    }

    pub fn validate_and_parse_payload(
        line: &str,
        id: &str,
        payload: &str,
        checksum: &str,
    ) -> Result<u16, ParserError> {
        // 1. Check lengths
        verify_hex_length(id, payload, checksum).map_err(|error_type| ParserError {
            invalid_line: String::from(line),
            error_type,
        })?;

        // 2. Check checksum
        verify_checksum(id, payload, checksum)?;

        // 3. Parse payload hex into u16
        u16::from_str_radix(payload.trim(), 16).map_err(|e| ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::InvalidHex(e),
        })
    }

    pub fn display(&self) {
        println!("REPORT:");
        println!("frames_matched: {}", self.count);
        match (self.min, self.max) {
            (Some(min), Some(max)) => {
                println!("min: {min}");
                println!("max: {max}");
                println!("avg: {}", self.avg);
            }
            _ => {
                println!("min: N/A");
                println!("max: N/A");
                println!("avg: N/A");
            }
        }
        println!("errors: {}", self.errors);
    }

    pub fn to_json_object(&self) -> String {
        let min = self.min.map_or("null".to_string(), |v| v.to_string());
        let max = self.max.map_or("null".to_string(), |v| v.to_string());
        let avg = if self.count > 0 {
            format!("{:.2}", self.avg)
        } else {
            "null".to_string()
        };

        format!(
            "{{\n    \"frames_matched\": {},\n    \"min\": {},\n    \"max\": {},\n    \"avg\": {},\n    \"errors\": {}\n  }}",
            self.count, min, max, avg, self.errors
        )
    }

    pub fn to_csv_row(&self, label: &str) -> String {
        let min = self.min.map_or("N/A".to_string(), |v| v.to_string());
        let max = self.max.map_or("N/A".to_string(), |v| v.to_string());
        let avg = if self.count > 0 {
            format!("{:.2}", self.avg)
        } else {
            "N/A".to_string()
        };

        format!("{},{},{},{},{},{}", label, self.count, min, max, avg, self.errors)
    }

}

pub fn calc_checksum(id_hex: &str, payload_hex: &str) -> Result<u8, ErrorType> {
    let id = u8::from_str_radix(id_hex.trim(), 16).map_err(ErrorType::InvalidHex)?;
    let payload = u16::from_str_radix(payload_hex.trim(), 16).map_err(ErrorType::InvalidHex)?;
    let [hi, lo] = payload.to_be_bytes();
    Ok(id.wrapping_add(hi).wrapping_add(lo))
}

pub fn verify_checksum(id_hex: &str, payload_hex: &str, checksum_hex: &str) -> Result<u8, ParserError> {
    let expected = calc_checksum(id_hex, payload_hex).map_err(|error_type| ParserError {
        invalid_line: format!("{}:{}:{}", id_hex, payload_hex, checksum_hex),
        error_type,
    })?;

    let actual = u8::from_str_radix(checksum_hex.trim(), 16).map_err(|e| ParserError {
        invalid_line: format!("{}:{}:{}", id_hex, payload_hex, checksum_hex),
        error_type: ErrorType::InvalidHex(e),
    })?;


    if actual == expected {
        Ok(actual)
    } else {
        Err(ParserError {
            invalid_line: format!("{}:{}:{}", id_hex, payload_hex, checksum_hex),
            error_type: ErrorType::BadChecksum {
                expected,
                got: actual,
            },
        })
    }
}

fn verify_hex_length(id_hex: &str, payload_hex: &str, checksum_hex: &str) -> Result<(), ErrorType> {
    if id_hex.trim().len() != 2 {
        return Err(ErrorType::InvalidIDLength(id_hex.trim().len()));
    }
    if payload_hex.trim().len() != 4 {
        return Err(ErrorType::InvalidPayloadLength(payload_hex.trim().len()));
    }
    if checksum_hex.trim().len() != 2 {
        return Err(ErrorType::InvalidChecksumLength(checksum_hex.trim().len()));
    }
    Ok(())
}

pub fn build_json_report(overall: &Status, per_id: &BTreeMap<String, Status>) -> String {
    let mut by_id_entries = Vec::new();
    for (id, status) in per_id {
        by_id_entries.push(format!("    \"{}\": {}", id, status.to_json_object().replace("\n  ", "\n    ")));
    }

    let by_id_body = if by_id_entries.is_empty() {
        String::from("  {}")
    } else {
        format!("{{\n{}\n  }}", by_id_entries.join(",\n"))
    };

    format!(
        "{{\n  \"overall\": {},\n  \"by_id\": {}\n}}\n",
        overall.to_json_object(),
        by_id_body.trim_start()
    )
}

pub fn build_csv_report(overall: &Status, per_id: &BTreeMap<String, Status>) -> String {
    let mut lines = vec![String::from("id,frames_matched,min,max,avg,errors")];
    lines.push(overall.to_csv_row("OVERALL"));
    for (id, status) in per_id {
        lines.push(status.to_csv_row(id));
    }
    lines.join("\n") + "\n"
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_checksum() {
        let id = "1A";
        let payload = "1234";
        let checksum = calc_checksum(id, payload).unwrap();
        assert_eq!(checksum, 0x1A + 0x12 + 0x34);
    }

    #[test]
    fn test_verify_checksum() {
        let id = "1A";
        let payload = "1234";
        let checksum = calc_checksum(id, payload).unwrap();
        let result =    verify_checksum(id, payload, &format!("{:02X}", checksum));
        assert!(result.is_ok());
    }

    #[test]
    fn test_verify_checksum_failure() {
        let id = "1A";
        let payload = "1234";
        let wrong_checksum = "FF";
        let result = verify_checksum(id, payload, wrong_checksum);
        assert!(result.is_err());
    }

    #[test]
    fn test_verify_hex_length() {
        assert!(verify_hex_length("1A", "1234", "FF").is_ok());
        assert!(verify_hex_length("1A", "123", "FF").is_err());
        assert!(verify_hex_length("1A", "1234", "F").is_err());
        assert!(verify_hex_length("1", "1234", "FF").is_err());
    }

    #[test]
    fn test_record() {
        let mut status = Status::new();
        assert!(status.record(10).is_ok());
        assert_eq!(status.count, 1);
        assert_eq!(status.min, Some(10));
        assert_eq!(status.max, Some(10));
        assert_eq!(status.sum, 10);
        assert_eq!(status.avg, 10.0);

        assert!(status.record(20).is_ok());
        assert_eq!(status.count, 2);
        assert_eq!(status.min, Some(10));
        assert_eq!(status.max, Some(20));
        assert_eq!(status.sum, 30);
        assert_eq!(status.avg, 15.0);
    }

    #[test]
    fn test_record_overflow() {
        let mut status = Status::new();
        status.sum = u64::MAX - 1;
        assert!(status.record(10).is_err());
    }

    #[test]
    fn test_display() {
        let mut status = Status::new();
        status.record(10).unwrap();
        status.record(20).unwrap();
        status.update_error();
        status.display();
    }

    #[test]
    fn test_to_json_object() {
        let mut status = Status::new();
        status.record(10).unwrap();
        status.record(20).unwrap();
        status.update_error();
        let json = status.to_json_object();
        assert!(json.contains("\"frames_matched\": 2"));
        assert!(json.contains("\"min\": 10"));
        assert!(json.contains("\"max\": 20"));
        assert!(json.contains("\"avg\": 15.0"));
        assert!(json.contains("\"errors\": 1"));
    }

    #[test]
    fn test_to_csv_row() {
        let mut status = Status::new();
        status.record(10).unwrap();
        status.record(20).unwrap();
        status.update_error();
        let csv_row = status.to_csv_row("TEST");
        assert_eq!(csv_row, "TEST,2,10,20,15.00,1");
    }

    #[test]
    fn test_build_json_report() {
        let mut overall = Status::new();
        overall.record(10).unwrap();
        overall.record(20).unwrap();
        overall.update_error();

        let mut per_id = std::collections::BTreeMap::new();
        let mut status1 = Status::new();
        status1.record(30).unwrap();
        per_id.insert("ID1".to_string(), status1);

        let json_report = build_json_report(&overall, &per_id);
        assert!(json_report.contains("\"overall\":"));
        assert!(json_report.contains("\"by_id\":"));
    }

    #[test]
    fn test_build_csv_report() {
        let mut overall = Status::new();
        overall.record(10).unwrap();
        overall.record(20).unwrap();
        overall.update_error();

        let mut per_id = std::collections::BTreeMap::new();
        let mut status1 = Status::new();
        status1.record(30).unwrap();
        per_id.insert("ID1".to_string(), status1);

        let csv_report = build_csv_report(&overall, &per_id);
        assert!(csv_report.contains("OVERALL"));
        assert!(csv_report.contains("ID1"));
    }

    #[test]
    fn test_update_error() {
        let mut status = Status::new();
        status.update_error();
        assert_eq!(status.errors, 1);
    }

    #[test]
    fn test_record_and_update_error() {
        let mut status = Status::new();
        status.record(10).unwrap();
        status.update_error();
        assert_eq!(status.count, 1);
        assert_eq!(status.errors, 1);
    }

}
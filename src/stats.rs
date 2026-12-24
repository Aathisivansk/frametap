
use crate::error::ParserError;
use crate::error::ErrorType;

use std::collections::BTreeMap;

pub struct Status {
    count: u64,
    min: Option<u16>,
    max: Option<u16>,
    sum: u64,
    errors: u64,
}

impl Status {
    pub fn new() -> Self {
        Self {
            count: 0,
            min: None,
            max: None,
            sum: 0,
            errors: 0,
        }
    }

    pub fn update_error(&mut self) {
        self.errors += 1;
    }

    pub fn record(&mut self, data: u16) -> Result<(), ErrorType> {
        self.count += 1;
        self.sum = self.sum.checked_add(u64::from(data)).ok_or(ErrorType::SumOverflow)?;
        self.min = Some(self.min.map_or(data, |m| m.min(data)));
        self.max = Some(self.max.map_or(data, |m| m.max(data)));
        Ok(())
    }

    pub fn validate_and_parse_payload(
        line: &str,
        id_hex: &str,
        payload_hex: &str,
        checksum_hex: &str,
    ) -> Result<(u8, u16), ParserError> {
        let id_str = id_hex.trim();
        let payload_str = payload_hex.trim();
        let checksum_str = checksum_hex.trim();

        // 1. Check lengths
        verify_hex_length(id_str, payload_str, checksum_str).map_err(|error_type| ParserError {
            invalid_line: String::from(line),
            error_type,
        })?;

        // 2. Parse ONCE
        let id = u8::from_str_radix(id_str, 16).map_err(|e| ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::InvalidHex(e),
        })?;
        let payload = u16::from_str_radix(payload_str, 16).map_err(|e| ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::InvalidHex(e),
        })?;
        let actual = u8::from_str_radix(checksum_str, 16).map_err(|e| ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::InvalidHex(e),
        })?;

        // 3. Verify checksum using the already-parsed numbers (zero re-parsing)
        let [hi, lo] = payload.to_be_bytes();
        let expected = id.wrapping_add(hi).wrapping_add(lo);
        if actual != expected {
            return Err(ParserError {
                invalid_line: String::from(line),
                error_type: ErrorType::BadChecksum { expected, got: actual },
            });
        }

        Ok((id, payload))
    }

    pub fn display(&self) {
        println!("\nREPORT:");
        println!("frames_matched: {}", self.count);
        match (self.min, self.max) {
            (Some(min), Some(max)) => {
                println!("min: {min}");
                println!("max: {max}");
                println!("avg: {}", self.sum as f64/self.count as f64);
            }
            _ => {
                println!("min: N/A");
                println!("max: N/A");
                println!("avg: N/A");
            }
        }
        println!("errors: {}", self.errors);
    }

    
    pub fn write_json<W: Write>(&self, out: &mut W, indent: &str) -> io::Result<()> {
        let min = self.min.map_or_else(|| "null".to_string(), |v| v.to_string());
        let max = self.max.map_or_else(|| "null".to_string(), |v| v.to_string());
        let avg = if self.count > 0 {
            format!("{:.2}", self.sum as f64 / self.count as f64)
        } else {
            "null".to_string()
        };

        writeln!(out, "{{")?;
        writeln!(out, "{indent}  \"frames_matched\": {},", self.count)?;
        writeln!(out, "{indent}  \"min\": {min},")?;
        writeln!(out, "{indent}  \"max\": {max},")?;
        writeln!(out, "{indent}  \"avg\": {avg},")?;
        writeln!(out, "{indent}  \"errors\": {}", self.errors)?;
        write!(out, "{indent}}}")
    }

    pub fn write_csv_row<W: Write>(&self, out: &mut W, label: &str) -> io::Result<()> {
        let min = self.min.map_or_else(|| "N/A".to_string(), |v| v.to_string());
        let max = self.max.map_or_else(|| "N/A".to_string(), |v| v.to_string());
        let avg = if self.count > 0 {
            format!("{:.2}", self.sum as f64 / self.count as f64)
        } else {
            "N/A".to_string()
        };

        writeln!(
            out,
            "{label},{},{min},{max},{avg},{}",
            self.count, self.errors
        )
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

use std::io::{self, Write};

pub fn write_json_report<W: Write>(
    out: &mut W,
    overall: &Status,
    per_id: &BTreeMap<u8, Status>,
) -> io::Result<()> {
    writeln!(out, "{{")?;
    write!(out, "  \"overall\": ")?;
    overall.write_json(out, "  ")?;
    writeln!(out, ",")?;

    if per_id.is_empty() {
        writeln!(out, "  \"by_id\": {{}}")?;
    } else {
        writeln!(out, "  \"by_id\": {{")?;
        let mut iter = per_id.iter().peekable();
        while let Some((id, status)) = iter.next() {
            write!(out, "    \"{:02X}\": ", id)?;
            status.write_json(out, "    ")?;
            if iter.peek().is_some() {
                writeln!(out, ",")?;
            } else {
                writeln!(out)?;
            }
        }
        writeln!(out, "  }}")?;
    }
    writeln!(out, "}}")
}

pub fn write_csv_report<W: Write>(
    out: &mut W,
    overall: &Status,
    per_id: &BTreeMap<u8, Status>,
) -> io::Result<()> {
    writeln!(out, "id,frames_matched,min,max,avg,errors")?;
    overall.write_csv_row(out, "OVERALL")?;
    for (id, status) in per_id {
        let label = format!("{:02X}", id);
        status.write_csv_row(out, &label)?;
    }
    Ok(())
}


#[cfg(test)]
mod tests {
    use super::*;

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

        assert!(status.record(20).is_ok());
        assert_eq!(status.count, 2);
        assert_eq!(status.min, Some(10));
        assert_eq!(status.max, Some(20));
        assert_eq!(status.sum, 30);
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

use crate::error::ParserError;
use crate::error::ErrorType;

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

    pub fn analyse(
        &mut self,
        line: &str,
        id: &str,
        payload: &str,
        checksum: &str,
    ) -> Result<&mut Status, ParserError> {

        match verify_hex_length(id, payload, checksum) {
            Ok(_) => {}
            Err(err) => {
                self.update_error();
                return Err(ParserError {
                    invalid_line: String::from(line),
                    error_type: err,
                });
            }
        }

        match verify_checksum(id, payload, checksum) {
            Ok(_) => {}
            Err(err) => {
                self.update_error();
                return Err(ParserError {
                    invalid_line: String::from(line),
                    error_type: err.error_type,
                });
            }
        }

        let data = match u16::from_str_radix(payload.trim(), 16) {
            Ok(data) => data,
            Err(e) => {
                self.update_error();
                return Err(ParserError {
                    invalid_line: String::from(line),
                    error_type: ErrorType::InvalidHex(e),
                });
            }
        };

        self.count += 1;
        self.sum = self
            .sum
            .checked_add(u64::from(data))
            .ok_or_else(|| {
                self.update_error();
                ParserError {
                    invalid_line: String::from(line),
                    error_type: ErrorType::SumOverflow,
                }
            })?;

        self.avg = (self.sum as f64) / (self.count as f64);

        self.min = Some(self.min.map_or(data, |m| m.min(data)));
        self.max = Some(self.max.map_or(data, |m| m.max(data)));

        Ok(self)
    }

    pub fn display_csv(&self) {
        println!("frames_matched,min,max,avg,errors");
        match (self.min, self.max) {
            (Some(min), Some(max)) => {
                println!("{},{},{},{:.2},{}", self.count, min, max, self.avg, self.errors);
            }
            _ => {
                println!("{},N/A,N/A,N/A,{}", self.count, self.errors);
            }
        }
    }

    pub fn display_json(&self) {
        let min = self.min.map_or("null".to_string(), |v| v.to_string());
        let max = self.max.map_or("null".to_string(), |v| v.to_string());
        let avg = if self.count > 0 {
            format!("{:.2}", self.avg)
        } else {
            "null".to_string()
        };
        
        println!(
            "{{\n  \"frames_matched\": {},\n  \"min\": {},\n  \"max\": {},\n  \"avg\": {},\n  \"errors\": {}\n}}",
            self.count, min, max, avg, self.errors
        );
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
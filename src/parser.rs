use crate::config::{Command, Config};
use crate::error::{ErrorType, MissingField, ParserError};

pub struct Frame<'a> {
    pub id: &'a str,
    pub payload: &'a str,
    pub checksum: &'a str,
}

impl<'a> Frame<'a> {
    pub fn new(id: &'a str, payload: &'a str, checksum: &'a str) -> Self {
        Frame { id, payload, checksum }
    }
}

pub fn parser<'a>(line: &'a str, config: &Config) -> Result<Option<Frame<'a>>, ParserError> {
    let colon_count = line.matches(':').count();
    if colon_count != 2 {
        return Err(ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::UnmatchColanCount {
                expected: 2,
                actual: colon_count,
            },
        });
    }

    let mut parts = line.splitn(3, ':');
    let id = parts.next().unwrap_or("");
    let payload = parts.next().unwrap_or("");
    let checksum = parts.next().unwrap_or("");

    let mut missing = Vec::new();
    if id.trim().is_empty() {
        missing.push(MissingField::Id);
    }
    if payload.trim().is_empty() {
        missing.push(MissingField::Payload);
    }
    if checksum.trim().is_empty() {
        missing.push(MissingField::Checksum);
    }

    if !missing.is_empty() {
        return Err(ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::MissingFields(missing),
        });
    }

    match &config.command {
        Command::Stats { id: Some(target_id) } => {
            if id.trim().eq_ignore_ascii_case(target_id.trim())  {
                Ok(Some(Frame::new(id, payload, checksum)))
            } else {
                Ok(None)
            }
        }
        Command::Stats { id: None } | Command::Analyze { .. } => {
            Ok(Some(Frame::new(id, payload, checksum)))
        }
    }
}
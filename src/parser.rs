use crate::config::{Command, Config};
use crate::error::{ErrorType, MissingField, ParserError};

#[derive(Debug)]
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
    let (id, rest) = line.split_once(':').ok_or_else(|| ParserError {
        invalid_line: String::from(line),
        error_type: ErrorType::UnmatchColanCount {
            expected: 2,
            actual: 0,
        },
    })?;

    let (payload, checksum) = rest.split_once(':').ok_or_else(|| ParserError {
        invalid_line: String::from(line),
        error_type: ErrorType::UnmatchColanCount {
            expected: 2,
            actual: 1,
        },
    })?;

    if checksum.contains(':') {
        let actual = 2 + checksum.matches(':').count();
        return Err(ParserError {
            invalid_line: String::from(line),
            error_type: ErrorType::UnmatchColanCount {
                expected: 2,
                actual,
            },
        });
    }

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
            if id.trim().eq_ignore_ascii_case(target_id.trim()) {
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
#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parser_valid_line() {
        let config = Config {
            command: Command::Stats { id: None },
            file_path: String::from("dummy.log"),
        };
        let line = "01:ABCD:EF";
        let frame = parser(line, &config).unwrap().unwrap();
        assert_eq!(frame.id, "01");
        assert_eq!(frame.payload, "ABCD");
        assert_eq!(frame.checksum, "EF");
    }

    #[test]
    fn test_parser_missing_fields() {
        let config = Config {
            command: Command::Stats { id: None },
            file_path: String::from("dummy.log"),
        };
        let line = "01::";
        let err = parser(line, &config).unwrap_err();
        match err.error_type {
            ErrorType::MissingFields(ref missing) => {
                assert!(missing.contains(&MissingField::Payload));
                assert!(missing.contains(&MissingField::Checksum));
            }
            _ => panic!("Expected MissingFields error"),
        }
    }

    #[test]
    fn test_parser_colon_count_mismatch() {
        let config = Config {
            command: Command::Stats { id: None },
            file_path: String::from("dummy.log"),
        };
        let line = "01:ABCD";
        let err = parser(line, &config).unwrap_err();
        match err.error_type {
            ErrorType::UnmatchColanCount { expected, actual } => {
                assert_eq!(expected, 2);
                assert_eq!(actual, 1);
            }
            _ => panic!("Expected UnmatchColanCount error"),
        }
    }

}
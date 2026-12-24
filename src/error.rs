use std::{fmt, num::ParseIntError};

#[derive(Debug, PartialEq)]
pub enum MissingField {
    Id,
    Payload,
    Checksum,
}

#[derive(Debug)]
pub enum ErrorType {
    UnmatchColanCount { expected: usize, actual: usize },
    MissingFields(Vec<MissingField>),
    BadChecksum {expected: u8, got: u8 },
    InvalidIDLength(usize),
    InvalidPayloadLength(usize),
    InvalidChecksumLength(usize),
    InvalidHex(ParseIntError),
    SumOverflow,
}

#[derive(Debug)]
pub struct ParserError {
    pub invalid_line: String,
    pub error_type: ErrorType,
}

impl fmt::Display for ErrorType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorType::UnmatchColanCount { expected, actual } => {
                write!(f, "Colon count mismatch: expected {}, found {}", expected, actual)
            }
            ErrorType::MissingFields(missing) => {
                write!(f, "Missing following Fields: ")?;
                for i in missing {
                    write!(f, "{} ", i)?;
                }
                Ok(())
            }
            ErrorType::BadChecksum { expected, got } => {
                write!(f, "BadChecksum (expected 0x{:02X}, got 0x{:02X})", expected, got)
            }
            ErrorType::InvalidIDLength(len) => write!(f, "Invalid ID Length: {}", len),
            ErrorType::InvalidPayloadLength(len) => write!(f, "Invalid Payload Length: {}", len),
            ErrorType::InvalidChecksumLength(len) => write!(f, "Invalid Checksum Length: {}", len),
            ErrorType::InvalidHex(e) => write!(f, "Invalid Hex: {}", e),
            ErrorType::SumOverflow => write!(f, "Sum Overflow"),
        }
    }
}

impl fmt::Display for MissingField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MissingField::Id => write!(f, "ID"),
            MissingField::Payload => write!(f, "Payload"),
            MissingField::Checksum => write!(f, "Checksum"),
        }
    }
}

impl fmt::Display for ParserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "ParserError on Line: {} \n ErrorType: {}",
            self.invalid_line, self.error_type
        )
    }
}

pub struct FileError {
    pub message: String,
}

impl From<std::io::Error> for FileError {
    fn from(err: std::io::Error) -> Self {
        FileError {
            message: err.to_string(),
        }
    }
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FileError: {}", self.message)
    }
}
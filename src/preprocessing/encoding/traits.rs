use std::error::Error;
use std::fmt;

pub trait Encoder {
    fn encode(&self, input: &str) -> Result<String, EncodingError>;
}

#[derive(Debug)]
pub struct EncodingError {
    details: String,
}

impl EncodingError {
    fn new(msg: &str) -> EncodingError {
        EncodingError {
            details: msg.to_string(),
        }
    }
}

impl fmt::Display for EncodingError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.details)
    }
}

impl Error for EncodingError {
    fn description(&self) -> &str {
        &self.details
    }
}
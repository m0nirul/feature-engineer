use std::error::Error;

enum ScalingError {
    InvalidInput,
    DivisionByZero,
    Unknown
}

impl std::fmt::Display for ScalingError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match *self {
            ScalingError::InvalidInput => write!(f, "Invalid input provided for scaling"),
            ScalingError::DivisionByZero => write!(f, "Division by zero encountered during scaling"),
            ScalingError::Unknown => write!(f, "An unknown error occurred during scaling"),
        }
    }
}

impl std::fmt::Debug for ScalingError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Error for ScalingError {}

pub trait Scaler {
    fn scale(&self, value: f64) -> Result<f64, ScalingError>;
    fn inverse_scale(&self, value: f64) -> Result<f64, ScalingError>;
}
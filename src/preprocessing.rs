use std::error::Error;

enum ScalingError {
    InvalidInput,
    DivisionByZero
}

impl std::fmt::Display for ScalingError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ScalingError::InvalidInput => write!(f, "Invalid input for scaling"),
            ScalingError::DivisionByZero => write!(f, "Division by zero error"),
        }
    }
}

impl std::fmt::Debug for ScalingError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Error for ScalingError {}

pub fn min_max_scaling(data: &mut Vec<f64>, min: f64, max: f64) -> Result<(), ScalingError> {
    if min >= max {
        return Err(ScalingError::DivisionByZero);
    }
    for value in data.iter_mut() {
        *value = (*value - min) / (max - min);
    }
    Ok(())
}

pub fn standard_scaling(data: &mut Vec<f64>, mean: f64, stddev: f64) -> Result<(), ScalingError> {
    if stddev == 0.0 {
        return Err(ScalingError::DivisionByZero);
    }
    for value in data.iter_mut() {
        *value = (*value - mean) / stddev;
    }
    Ok(())
}
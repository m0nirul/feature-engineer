use crate::preprocessing::scaling::traits::{Scaler, ScalingError};

pub struct StandardScaler {
    mean: f64,
    std_dev: f64,
}

impl StandardScaler {
    pub fn new(mean: f64, std_dev: f64) -> Self {
        if std_dev == 0.0 {
            panic!("Standard deviation cannot be zero");
        }
        StandardScaler { mean, std_dev }
    }
}

impl Scaler for StandardScaler {
    fn scale(&self, value: f64) -> Result<f64, ScalingError> {
        if self.std_dev == 0.0 {
            return Err(ScalingError::DivisionByZero);
        }
        Ok((value - self.mean) / self.std_dev)
    }

    fn inverse_scale(&self, value: f64) -> Result<f64, ScalingError> {
        if self.std_dev == 0.0 {
            return Err(ScalingError::DivisionByZero);
        }
        Ok(value * self.std_dev + self.mean)
    }
}
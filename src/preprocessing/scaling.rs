use crate::preprocessing::Scaler;

pub struct MinMaxScaler {
    min: f64,
    max: f64,
}

impl MinMaxScaler {
    pub fn new(min: f64, max: f64) -> Self {
        Self { min, max }
    }

    pub fn scale(&self, value: f64) -> f64 {
        (value - self.min) / (self.max - self.min)
    }
}

impl Scaler for MinMaxScaler {
    fn fit_transform(&self, data: &mut [f64]) {
        for value in data.iter_mut() {
            *value = self.scale(*value);
        }
    }
}
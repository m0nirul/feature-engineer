use crate::preprocessing::scaling::traits::ScalerTrait;

pub struct StandardScaler {
    mean: f64,
    std_dev: f64,
}

impl StandardScaler {
    pub fn new() -> Self {
        StandardScaler {
            mean: 0.0,
            std_dev: 1.0,
        }
    }
}

impl ScalerTrait for StandardScaler {
    fn fit(&mut self, data: &[f64]) -> Result<(), String> {
        if data.is_empty() {
            return Err("Data is empty".to_string());
        }
        let sum: f64 = data.iter().sum();
        self.mean = sum / data.len() as f64;
        let variance: f64 = data.iter().map(|&x| (x - self.mean).powi(2)).sum::<f64>() / data.len() as f64;
        self.std_dev = variance.sqrt();
        Ok(())
    }
    fn transform(&self, data: &[f64]) -> Result<Vec<f64>, String> {
        if self.std_dev == 0.0 {
            return Err("Standard deviation is zero".to_string());
        }
        Ok(data.iter().map(|&x| (x - self.mean) / self.std_dev).collect())
    }
}
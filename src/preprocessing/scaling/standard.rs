use std::error::Error;

trait StandardScaler {
    fn fit(&mut self, data: &[f64]) -> Result<(), Box<dyn Error>>;
    fn transform(&self, data: &[f64]) -> Vec<f64>;
}

struct StandardScalerImpl {
    mean: f64,
    std_dev: f64,
}

impl StandardScalerImpl {
    fn new() -> Self {
        StandardScalerImpl {
            mean: 0.0,
            std_dev: 1.0,
        }
    }
}

impl StandardScaler for StandardScalerImpl {
    fn fit(&mut self, data: &[f64]) -> Result<(), Box<dyn Error>> {
        let sum: f64 = data.iter().sum();
        self.mean = sum / data.len() as f64;
        let variance: f64 = data.iter().map(|&x| (x - self.mean).powi(2)).sum::<f64>() / data.len() as f64;
        self.std_dev = variance.sqrt();
        Ok(())
    }
    fn transform(&self, data: &[f64]) -> Vec<f64> {
        data.iter().map(|&x| (x - self.mean) / self.std_dev).collect()
    }
}

use crate::preprocessing::scaling::Scaler;

pub trait ScalerTrait {
    fn fit(&mut self, data: &[f64]) -> Result<(), String>;
    fn transform(&self, data: &[f64]) -> Result<Vec<f64>, String>;
    fn fit_transform(&mut self, data: &[f64]) -> Result<Vec<f64>, String> {
        self.fit(data)?;
        self.transform(data)
    }
}
pub trait Encoder {
    fn fit(&mut self, data: &[&str]) -> Result<(), String>;
    fn transform(&self, data: &[&str]) -> Result<Vec<Vec<f64>>, String>;
}
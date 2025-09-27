pub trait ScalerTrait {
    fn fit(&mut self, data: &[f64]);
    fn transform(&self, data: &[f64]) -> Vec<f64>;
}

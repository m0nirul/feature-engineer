use crate::preprocessing::scaling::traits::ScalerTrait;

pub struct PolynomialScaler {
    degree: usize,
}

impl PolynomialScaler {
    pub fn new(degree: usize) -> Self {
        Self { degree }
    }
}

impl ScalerTrait for PolynomialScaler {
    fn fit(&mut self, _data: &[f64]) {
        // Fit method for polynomial scaling
    }
    
    fn transform(&self, data: &[f64]) -> Vec<f64> {
        let mut transformed = Vec::new();
        for &value in data {
            let mut term = 1.0;
            for _ in 0..self.degree {
                term *= value;
                transformed.push(term);
            }
        }
        transformed
    }
}

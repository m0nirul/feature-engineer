use crate::preprocessing::scaling::ScalerTrait;

pub struct PolynomialScaler {
    degree: usize,
}

impl PolynomialScaler {
    pub fn new(degree: usize) -> Self {
        PolynomialScaler { degree }
    }
}

impl ScalerTrait for PolynomialScaler {
    fn fit(&mut self, _data: &[f64]) -> Result<(), String> {
        Ok(())
    }

    fn transform(&self, data: &[f64]) -> Result<Vec<f64>, String> {
        let mut transformed = vec![0.0; data.len() * self.degree];
        for (i, &value) in data.iter().enumerate() {
            for j in 0..self.degree {
                transformed[i * self.degree + j] = value.powi(j as i32);
            }
        }
        Ok(transformed)
    }
}
pub struct PolynomialFeatureGenerator {
    degree: usize,
}

impl PolynomialFeatureGenerator {
    pub fn new() -> Self {
        Self { degree: 2 }
    }

    pub fn generate(&self, data: &[f64]) -> Vec<f64> {
        let mut features = Vec::new();
        for &value in data {
            for i in 0..=self.degree {
                features.push(value.powi(i as i32))
            }
        }
        features
    }
}
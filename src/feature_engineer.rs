use crate::preprocessing::scaling::Scaler;
use crate::preprocessing::encoding::Encoder;
use crate::preprocessing::scaling::PolynomialFeatureGenerator;

pub struct FeatureEngineer {
    scaler: Scaler,
    encoder: Encoder,
    polynomial_generator: PolynomialFeatureGenerator,
}

impl FeatureEngineer {
    pub fn new() -> Self {
        Self {
            scaler: Scaler::new(),
            encoder: Encoder::new(),
            polynomial_generator: PolynomialFeatureGenerator::new(),
        }
    }

    pub fn generate_features(&self, data: &[f64]) -> Vec<f64> {
        let scaled_data = self.scaler.scale(data);
        let encoded_data = self.encoder.encode(&scaled_data);
        self.polynomial_generator.generate(&encoded_data)
    }
}
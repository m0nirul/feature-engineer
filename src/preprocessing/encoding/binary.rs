use crate::preprocessing::encoding::traits::BinaryEncoder;
use crate::preprocessing::traits::Encoder;

pub struct BinaryEncoderImpl;

impl BinaryEncoder for BinaryEncoderImpl {
    fn encode_binary(&self, value: &str) -> Vec<f64> {
        vec![value.parse::<f64>().unwrap_or(0.0)]
    }
}

impl Encoder for BinaryEncoderImpl {
    fn fit(&mut self, data: &[&str]) -> Result<(), String> {
        Ok(())
    }
    fn transform(&self, data: &[&str]) -> Result<Vec<Vec<f64>>, String> {
        Ok(data.iter().map(|&v| self.encode_binary(v)).collect())
    }
}
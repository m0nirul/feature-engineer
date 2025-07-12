use crate::preprocessing::encoding::EncodingStrategy;

pub struct OneHotEncoding;

impl EncodingStrategy for OneHotEncoding {
    fn encode(&self, data: &mut Vec<f64>) {
        // Implementation for one-hot encoding
    }
}
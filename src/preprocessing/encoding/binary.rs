use crate::preprocessing::encoding::EncodingStrategy;

pub struct BinaryEncoding;

impl EncodingStrategy for BinaryEncoding {
    fn encode(&self, data: &mut Vec<f64>) {
        // Implementation for binary encoding
    }
}
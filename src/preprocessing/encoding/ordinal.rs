use crate::preprocessing::encoding::Encoding;
use crate::preprocessing::encoding::EncodingError;

pub struct OrdinalEncoding;

impl Encoding for OrdinalEncoding {
    fn encode(&self, data: &[f64]) -> Result<Vec<f64>, EncodingError> {
        // Placeholder for ordinal encoding logic
        Ok(data.to_vec())
    }
}

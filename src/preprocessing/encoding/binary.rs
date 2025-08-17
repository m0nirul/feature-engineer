use crate::preprocessing::encoding::traits::*;

pub struct BinaryEncoder {
    categories: Vec<String>,
}

impl BinaryEncoder {
    pub fn new(categories: Vec<String>) -> Self {
        BinaryEncoder { categories }
    }
}

impl Encoder for BinaryEncoder {
    fn encode(&self, value: &str) -> Vec<f64> {
        let index = self.categories.iter().position(|x| x == value);
        vec![index.map(|i| i as f64).unwrap_or(0.0)]
    }
    fn decode(&self, encoded: &[f64]) -> Option<String> {
        if encoded.len() != 1 {
            return None;
        }
        let index = encoded[0] as usize;
        self.categories.get(index).cloned()
    }
}

impl EncoderBuilder for BinaryEncoder {
    fn build(&self) -> Box<dyn Encoder> {
        Box::new(BinaryEncoder {
            categories: self.categories.clone(),
        })
    }
}

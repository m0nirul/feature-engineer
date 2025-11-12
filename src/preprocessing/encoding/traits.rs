use crate::preprocessing::encoding::traits::EncodingTrait;

pub trait EncodingTrait {
    fn encode(&self, data: &[f64]) -> Vec<f64>;
    fn decode(&self, data: &[f64]) -> Vec<f64>;
}
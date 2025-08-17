use std::fmt::Debug;

pub trait Encoder: Debug {
    fn encode(&self, value: &str) -> Vec<f64>;
    fn decode(&self, encoded: &[f64]) -> Option<String>;
}

pub trait EncoderBuilder: Debug {
    fn build(&self) -> Box<dyn Encoder>;
}

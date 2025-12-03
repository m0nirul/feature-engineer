use crate::preprocessing::traits::Encoder;

pub trait BinaryEncoder: Encoder {
    fn encode_binary(&self, value: &str) -> Vec<f64>;
}

pub trait OneHotEncoder: Encoder {
    fn encode_one_hot(&self, value: &str) -> Vec<f64>;
}

pub trait OrdinalEncoder: Encoder {
    fn encode_ordinal(&self, value: &str) -> f64;
}
use crate::preprocessing::encoding::traits::Encoder;

pub struct BinaryEncoder;

impl Encoder for BinaryEncoder {
    fn encode(&self, value: &str) -> String {
        if value == "1" {
            "true".to_string()
        } else if value == "0" {
            "false".to_string()
        } else {
            panic!("Invalid binary value: {}", value);
        }
    }
}
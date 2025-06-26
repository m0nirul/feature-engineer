use serde::{Deserialize, Serialize};

pub trait Encoder {
    fn fit(&mut self, data: &Vec<Vec<String>>);
    fn transform(&self, data: &Vec<Vec<String>>) -> Vec<Vec<i32>>;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OneHotEncoder {
    categories: Vec<Vec<String>>,
    mappings: Vec<Vec<Vec<i32>>>,
}

impl OneHotEncoder {
    pub fn new() -> Self {
        OneHotEncoder {
            categories: Vec::new(),
            mappings: Vec::new(),
        }
    }
}

impl Encoder for OneHotEncoder {
    fn fit(&mut self, data: &Vec<Vec<String>>) {
        for row in data {
            for (i, value) in row.iter().enumerate() {
                if self.categories.len() <= i {
                    self.categories.push(Vec::new());
                    self.mappings.push(Vec::new());
                }
                if !self.categories[i].contains(&value) {
                    self.categories[i].push(value.clone());
                    let mut new_mapping = vec![0; self.categories[i].len()];
                    new_mapping[self.categories[i].len() - 1] = 1;
                    self.mappings[i].push(new_mapping);
                }
            }
        }
    }
    fn transform(&self, data: &Vec<Vec<String>>) -> Vec<Vec<i32>> {
        let mut encoded_data = Vec::new();
        for row in data {
            let mut encoded_row = Vec::new();
            for (i, value) in row.iter().enumerate() {
                let idx = self.categories[i].iter().position(|r| r == value).unwrap();
                encoded_row.extend_from_slice(&self.mappings[i][idx]);
            }
            encoded_data.push(encoded_row);
        }
        encoded_data
    }
}
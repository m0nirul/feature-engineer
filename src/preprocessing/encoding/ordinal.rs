use crate::preprocessing::encoding::traits::Encoder;

pub struct OrdinalEncoder {
    categories: Vec<Vec<String>>,
    mappings: Vec<Vec<usize>>
}

impl OrdinalEncoder {
    pub fn new(categories: Vec<Vec<String>>) -> Self {
        let mappings = categories.iter().map(|cat| {
            cat.iter().enumerate().map(|(i, _)| i).collect()
        }).collect();
        OrdinalEncoder { categories, mappings }
    }

    pub fn fit_transform(&mut self, data: &[Vec<String>]) -> Vec<Vec<usize>> {
        let mut transformed_data = vec![vec![]; data.len()];
        for (i, row) in data.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                if let Some(pos) = self.categories[j].iter().position(|r| r == value) {
                    transformed_data[i].push(self.mappings[j][pos]);
                } else {
                    panic!("Value not in categories: {}", value);
                }
            }
        }
        transformed_data
    }
}

impl Encoder for OrdinalEncoder {
    fn transform(&self, data: &[Vec<String>]) -> Vec<Vec<usize>> {
        let mut transformed_data = vec![vec![]; data.len()];
        for (i, row) in data.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                if let Some(pos) = self.categories[j].iter().position(|r| r == value) {
                    transformed_data[i].push(self.mappings[j][pos]);
                } else {
                    panic!("Value not in categories: {}", value);
                }
            }
        }
        transformed_data
    }
}

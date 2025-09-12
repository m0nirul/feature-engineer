#[cfg(test)]
mod tests {
    use super::*;
    use crate::preprocessing::encoding::{BinaryEncoder, OneHotEncoder, OrdinalEncoder};
    use crate::preprocessing::scaling::{MinMaxScaler, PolynomialScaler};

    #[test]
    fn test_ordinal_encoding() {
        let categories = vec![
            vec!["red".to_string(), "green".to_string(), "blue".to_string()],
            vec!["small".to_string(), "medium".to_string(), "large".to_string()]
        ];
        let data = vec![
            vec!["red".to_string(), "small".to_string()],
            vec!["green".to_string(), "medium".to_string()],
            vec!["blue".to_string(), "large".to_string()]
        ];
        let mut encoder = OrdinalEncoder::new(categories);
        let transformed = encoder.fit_transform(&data);
        assert_eq!(transformed, vec![
            vec![0, 0],
            vec![1, 1],
            vec![2, 2]
        ]);
    }
}

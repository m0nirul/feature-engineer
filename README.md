# Feature Engineer

A Rust library for automated feature engineering in machine learning.

## Features
- Automated feature generation
- Customizable transformations
- Integration with popular ML libraries

## Preprocessing
### Scaling
- **Min-Max Scaling**: Scales features to a fixed range, usually 0 to 1.
- **Standard Scaling**: Standardizes features to have a mean of 0 and a standard deviation of 1.
- **Polynomial Scaling**: Transforms features to a polynomial space.

### Encoding
- **Binary Encoding**: Encodes categorical variables into binary codes.
- **One-Hot Encoding**: Encodes categorical variables into a binary matrix.
- **Ordinal Encoding**: Encodes categorical variables into ordinal integers.

## Usage
```rust
use feature_engineer::preprocessing::scaling::MinMaxScaler;
use feature_engineer::preprocessing::encoding::OneHotEncoder;

let data = vec![1.0, 2.0, 3.0];
let scaler = MinMaxScaler::new();
let scaled_data = scaler.fit_transform(&data);

let categories = vec!['a', 'b', 'a'];
let encoder = OneHotEncoder::new();
let encoded_data = encoder.fit_transform(&categories);
```

## Contributing
Please open an issue or submit a pull request for any contributions.

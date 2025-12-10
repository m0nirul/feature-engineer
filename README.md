# Feature Engineer

A Rust library for automated feature engineering in machine learning.

## Features
- Automated feature generation
- Customizable transformations
- Integration with popular ML libraries

## Installation
Add the following to your Cargo.toml:

```toml
[dependencies]
feature-engineer = "0.1.0"
```

## Usage
```rust
use feature_engineer::FeatureEngineer;
use feature_engineer::preprocessing::scaling::StandardScaler;
use feature_engineer::preprocessing::encoding::OneHotEncoder;

fn main() {
    let mut fe = FeatureEngineer::new();
    fe.add_scaler(StandardScaler::new());
    fe.add_encoder(OneHotEncoder::new());
    let features = fe.fit_transform(&data);
    // Use features in your ML model
}
```

## API Documentation

### FeatureEngineer
- `new() -> FeatureEngineer`
  Creates a new FeatureEngineer instance.
- `add_scaler(scaler: Box<dyn ScalerTrait>) -> &mut Self`
  Adds a scaler to the feature engineering pipeline.
- `add_encoder(encoder: Box<dyn EncoderTrait>) -> &mut Self`
  Adds an encoder to the feature engineering pipeline.
- `fit_transform(data: &DataFrame) -> DataFrame`
  Fits the feature engineering pipeline to the data and transforms it.

### Scalers
- `StandardScaler`
  Standardizes features by removing the mean and scaling to unit variance.
- `MinMaxScaler`
  Transforms features by scaling each feature to a given range.
- `PolynomialScaler`
  Transforms features by adding polynomial features.

### Encoders
- `OneHotEncoder`
  Converts categorical features to one-hot encoded features.
- `BinaryEncoder`
  Converts categorical features to binary encoded features.
- `OrdinalEncoder`
  Converts categorical features to ordinal encoded features.

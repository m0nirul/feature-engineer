pub mod feature_engineer;
pub mod preprocessing;

pub use feature_engineer::FeatureEngineer;

pub fn create_preprocessor(feature_engineer: FeatureEngineer) -> preprocessing::Preprocessor {
    preprocessing::Preprocessor::new(feature_engineer)
}
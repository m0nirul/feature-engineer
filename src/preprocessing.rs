use crate::feature_engineer::FeatureEngineer;

pub struct Preprocessor {
    feature_engineer: FeatureEngineer,
}

impl Preprocessor {
    pub fn new(feature_engineer: FeatureEngineer) -> Self {
        Preprocessor {
            feature_engineer,
        }
    }

    pub fn preprocess(&self, data: &mut Vec<f64>) {
        // Placeholder for preprocessing logic
        self.feature_engineer.apply_transformations(data);
    }
}
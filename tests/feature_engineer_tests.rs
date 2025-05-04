use feature_engineer::FeatureEngineer;

#[test]
fn test_feature_generation() {
	let fe = FeatureEngineer::new();
	assert!(fe.generate_features().is_ok());
}

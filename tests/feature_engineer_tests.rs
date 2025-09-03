use crate::preprocessing::scaling::PolynomialScaler;

#[test]
fn test_polynomial_scaling() {
    let data = vec![1.0, 2.0, 3.0];
    let scaler = PolynomialScaler::new(3);
    let result = scaler.transform(&data).unwrap();
    assert_eq!(result, vec![1.0, 1.0, 1.0, 8.0, 4.0, 2.0, 27.0, 9.0, 3.0]);
}
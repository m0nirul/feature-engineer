#[cfg(test)]
mod tests {
    use super::*;
    use crate::preprocessing::{min_max_scaling, standard_scaling, ScalingError};
    
    #[test]
    fn test_min_max_scaling() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let min = 1.0;
        let max = 5.0;
        assert!(min_max_scaling(&mut data, min, max).is_ok());
        assert_eq!(data, vec![0.0, 0.25, 0.5, 0.75, 1.0]);
    }
    
    #[test]
    fn test_standard_scaling() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mean = 3.0;
        let stddev = 1.5811388300841898;
        assert!(standard_scaling(&mut data, mean, stddev).is_ok());
        assert_eq!(data, vec![-1.2649110640673518, -0.4216370213557842, 0.0, 0.4216370213557842, 1.2649110640673518]);
    }
    
    #[test]
    fn test_min_max_scaling_invalid() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let min = 5.0;
        let max = 1.0;
        assert!(min_max_scaling(&mut data, min, max).is_err());
    }
    
    #[test]
    fn test_standard_scaling_zero_stddev() {
        let mut data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mean = 3.0;
        let stddev = 0.0;
        assert!(standard_scaling(&mut data, mean, stddev).is_err());
    }
}
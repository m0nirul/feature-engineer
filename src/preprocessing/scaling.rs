pub fn normalize(data: &mut Vec<f64>) {
    let mean = data.iter().sum::<f64>() / data.len() as f64;
    let std_dev = (data.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / data.len() as f64).sqrt();
    for x in data.iter_mut() {
        *x = (*x - mean) / std_dev;
    }
}

pub mod scaling;
pub mod encoding;

pub trait Scaler {
    fn fit_transform(&self, data: &mut [f64]);
}

use std::fmt::Debug;

pub trait Preprocessor: Debug {
    fn fit(&mut self, data: &[f64]) -> Result<(), String>;
    fn transform(&self, data: &[f64]) -> Result<Vec<f64>, String>;
}

pub trait Encoder: Debug {
    fn fit(&mut self, data: &[String]) -> Result<(), String>;
    fn transform(&self, data: &[String]) -> Result<Vec<Vec<f64>>, String>;
}

pub trait Scaler: Debug {
    fn fit(&mut self, data: &[f64]) -> Result<(), String>;
    fn transform(&self, data: &[f64]) -> Result<Vec<f64>, String>;
}
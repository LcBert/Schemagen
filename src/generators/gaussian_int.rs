use rand_distr::{Distribution, Normal};

use crate::value::{Generator, Value};

pub struct GaussianInt {
    normal: Normal<f64>,
}

impl GaussianInt {
    pub fn new(mu: f64, sigma: f64) -> Self {
        assert!(sigma > 0.0, "sigma must be > 0.0");
        let normal = Normal::new(mu, sigma).unwrap();
        Self { normal }
    }
}

impl Generator for GaussianInt {
    fn next_value(&mut self, rng: &mut dyn rand::Rng) -> Value {
        let extracted = self.normal.sample(rng);
        Value::Int(extracted as i64)
    }
}

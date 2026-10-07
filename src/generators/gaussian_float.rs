use rand_distr::{Distribution, Normal};

use crate::{
    utils::round_float,
    value::{Generator, Value},
};

pub struct GaussianFloat {
    normal: Normal<f64>,
    decimals: Option<u32>,
}

impl GaussianFloat {
    pub fn new(mu: f64, sigma: f64, decimals: Option<u32>) -> Self {
        assert!(sigma > 0.0, "sigma must be > 0.0");
        let normal = Normal::new(mu, sigma).unwrap();
        Self { normal, decimals }
    }
}

impl Generator for GaussianFloat {
    fn next_value(&mut self, rng: &mut dyn rand::Rng) -> Value {
        let extracted = self.normal.sample(rng);
        Value::Float(round_float(extracted, self.decimals))
    }
}

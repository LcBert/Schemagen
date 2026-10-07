use rand_distr::{Distribution, Exp};

use crate::{
    utils::round_float,
    value::{Generator, Value},
};

pub struct Exponential {
    dist: Exp<f64>,
    decimals: Option<u32>,
}

impl Exponential {
    pub fn new(lambda: f64, decimals: Option<u32>) -> Self {
        assert!(lambda > 0.0, "lambda must be > 0.0");
        let dist = Exp::new(lambda).expect("valid lambda");
        Self { dist, decimals }
    }
}

impl Generator for Exponential {
    fn next_value(&mut self, rng: &mut dyn rand::Rng) -> Value {
        let sample = self.dist.sample(rng);
        Value::Float(round_float(sample, self.decimals))
    }
}

use rand_distr::{Distribution, Poisson};

use crate::value::{Generator, Value};

pub struct PoissonInt {
    dist: Poisson<f64>,
}

impl PoissonInt {
    pub fn new(lambda: f64) -> Self {
        assert!(lambda > 0.0, "lambda must be > 0.0");
        let dist = Poisson::new(lambda).expect("valid lambda");
        Self { dist }
    }
}

impl Generator for PoissonInt {
    fn next_value(&mut self, rng: &mut dyn rand::Rng) -> Value {
        let sample: f64 = self.dist.sample(rng);
        Value::Int(sample as i64)
    }
}

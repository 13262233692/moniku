use rand::Rng;
use rand_chacha::ChaCha8Rng;

use crate::types::OptionParams;

pub struct PathGenerator;

impl PathGenerator {
    pub fn generate_prices(
        params: &OptionParams,
        rng: &mut ChaCha8Rng,
    ) -> Vec<f64> {
        let n = params.monitoring_points;
        let dt = params.time_to_maturity / n as f64;

        let mut prices = Vec::with_capacity(n);
        let mut s = params.spot;

        if params.volatility == 0.0 {
            let drift = params.risk_free_rate * dt;
            for _ in 0..n {
                s *= drift.exp();
                prices.push(s);
            }
        } else {
            let drift = (params.risk_free_rate - 0.5 * params.volatility * params.volatility) * dt;
            let diffusion = params.volatility * dt.sqrt();
            for _ in 0..n {
                let z: f64 = rng.gen();
                let normal = super::math::norm_inv(z);
                s *= (drift + diffusion * normal).exp();
                prices.push(s);
            }
        }

        prices
    }
}

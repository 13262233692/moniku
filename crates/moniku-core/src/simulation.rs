use rand::SeedableRng;
use rayon::prelude::*;

use crate::path::PathGenerator;
use crate::pricing::{compute_average, compute_payoff, discount};
use crate::types::{OptionParams, SimulationResult, VarianceReduction};

pub struct MonteCarloEngine;

pub fn compute_result(payoffs: &[f64], num_paths: usize, params: &OptionParams, vr: VarianceReduction) -> SimulationResult {
    let n = payoffs.len() as f64;
    let mean = payoffs.iter().sum::<f64>() / n;
    let variance = if n > 1.0 {
        payoffs.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0)
    } else {
        0.0
    };
    let std_error = (variance / n).sqrt();
    let z = 1.96;
    let ci_low = mean - z * std_error;
    let ci_high = mean + z * std_error;

    SimulationResult {
        price: mean,
        standard_error: std_error,
        confidence_interval_95: (ci_low, ci_high),
        num_paths,
        average_type: params.average_type,
        option_style: params.style,
        variance_reduction: vr,
    }
}

pub fn simulate_plain(params: &OptionParams, num_paths: usize) -> Vec<f64> {
    let seeds: Vec<u64> = (0..num_paths).map(|i| i as u64).collect();

    seeds
        .par_iter()
        .map(|&seed| {
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let prices = PathGenerator::generate_prices(params, &mut rng);
            let avg = compute_average(&prices, params.average_type);
            let payoff = compute_payoff(avg, params);
            discount(payoff, params.risk_free_rate, params.time_to_maturity)
        })
        .collect()
}

impl MonteCarloEngine {
    pub fn simulate(params: &OptionParams, num_paths: usize, vr: VarianceReduction) -> SimulationResult {
        let payoffs = crate::variance_reduction::simulate_with_vr(params, num_paths, vr);
        compute_result(&payoffs, num_paths, params, vr)
    }
}

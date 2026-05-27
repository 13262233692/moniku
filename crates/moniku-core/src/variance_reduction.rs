use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use rayon::prelude::*;

use crate::math::norm_inv;
use crate::pricing::{compute_average, compute_payoff, discount};
use crate::types::{AverageType, OptionParams, OptionStyle, VarianceReduction};

fn generate_normal_samples(rng: &mut ChaCha8Rng, n: usize) -> Vec<f64> {
    (0..n).map(|_| norm_inv(rng.gen::<f64>())).collect()
}

fn prices_from_normals(params: &OptionParams, normals: &[f64]) -> Vec<f64> {
    let n = params.monitoring_points;
    let dt = params.time_to_maturity / n as f64;
    let drift = (params.risk_free_rate - 0.5 * params.volatility * params.volatility) * dt;
    let diffusion = params.volatility * dt.sqrt();

    let mut prices = Vec::with_capacity(n);
    let mut s = params.spot;
    for &z in normals {
        s *= (drift + diffusion * z).exp();
        prices.push(s);
    }
    prices
}

fn prices_from_normals_shifted(params: &OptionParams, normals: &[f64], mu_shift: f64) -> Vec<f64> {
    let n = params.monitoring_points;
    let dt = params.time_to_maturity / n as f64;
    let shifted_drift = (params.risk_free_rate - 0.5 * params.volatility * params.volatility + mu_shift) * dt;
    let diffusion = params.volatility * dt.sqrt();

    let mut prices = Vec::with_capacity(n);
    let mut s = params.spot;
    for &z in normals {
        s *= (shifted_drift + diffusion * z).exp();
        prices.push(s);
    }
    prices
}

fn likelihood_ratio(params: &OptionParams, normals: &[f64], mu_shift: f64) -> f64 {
    let n = params.monitoring_points as f64;
    let dt = params.time_to_maturity / n;
    let sum_z: f64 = normals.iter().sum();
    let sigma = params.volatility;
    let lambda = mu_shift / sigma;
    let exponent = -lambda * sum_z * dt.sqrt() - 0.5 * lambda * lambda * params.time_to_maturity;
    exponent.exp()
}

pub fn closed_form_geometric_asian(params: &OptionParams) -> f64 {
    let n = params.monitoring_points as f64;
    let sigma = params.volatility;
    let r = params.risk_free_rate;
    let t = params.time_to_maturity;
    let s0 = params.spot;
    let k = params.strike;

    let sigma_hat_sq = sigma * sigma * (n + 1.0) * (2.0 * n + 1.0) / (6.0 * n * n);
    let sigma_hat = sigma_hat_sq.sqrt();

    let mean_ln_g = (r - 0.5 * sigma * sigma) * t * (n + 1.0) / (2.0 * n);

    let forward = s0 * (mean_ln_g + 0.5 * sigma_hat_sq * t).exp();

    let d1 = ((forward / k).ln() + 0.5 * sigma_hat_sq * t) / (sigma_hat * t.sqrt());
    let d2 = d1 - sigma_hat * t.sqrt();

    let nd1 = 0.5 * (1.0 + erf(d1 / std::f64::consts::SQRT_2));
    let nd2 = 0.5 * (1.0 + erf(d2 / std::f64::consts::SQRT_2));

    let df = (-r * t).exp();
    match params.style {
        OptionStyle::Call => df * (forward * nd1 - k * nd2),
        OptionStyle::Put => df * (k * (1.0 - nd2) - forward * (1.0 - nd1)),
    }
}

fn erf(x: f64) -> f64 {
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;

    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();

    let t = 1.0 / (1.0 + p * x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();

    sign * y
}

pub fn simulate_antithetic(params: &OptionParams, num_paths: usize) -> Vec<f64> {
    let half_paths = num_paths.div_ceil(2);
    let seeds: Vec<u64> = (0..half_paths).map(|i| i as u64).collect();

    seeds
        .par_iter()
        .map(|&seed| {
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let normals = generate_normal_samples(&mut rng, params.monitoring_points);
            let neg_normals: Vec<f64> = normals.iter().map(|z| -z).collect();

            let prices_pos = prices_from_normals(params, &normals);
            let prices_neg = prices_from_normals(params, &neg_normals);

            let avg_pos = compute_average(&prices_pos, params.average_type);
            let avg_neg = compute_average(&prices_neg, params.average_type);

            let payoff_pos = compute_payoff(avg_pos, params);
            let payoff_neg = compute_payoff(avg_neg, params);

            let payoff = 0.5 * (payoff_pos + payoff_neg);
            discount(payoff, params.risk_free_rate, params.time_to_maturity)
        })
        .collect()
}

pub fn simulate_control_variate(params: &OptionParams, num_paths: usize) -> Vec<f64> {
    let seeds: Vec<u64> = (0..num_paths).map(|i| i as u64).collect();

    let pairs: Vec<(f64, f64)> = seeds
        .par_iter()
        .map(|&seed| {
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let normals = generate_normal_samples(&mut rng, params.monitoring_points);
            let prices = prices_from_normals(params, &normals);

            let avg_arith = compute_average(&prices, AverageType::Arithmetic);
            let avg_geom = compute_average(&prices, AverageType::Geometric);

            let payoff_arith = compute_payoff(avg_arith, params);
            let payoff_geom = compute_payoff(avg_geom, params);

            let disc_arith = discount(payoff_arith, params.risk_free_rate, params.time_to_maturity);
            let disc_geom = discount(payoff_geom, params.risk_free_rate, params.time_to_maturity);

            (disc_arith, disc_geom)
        })
        .collect();

    let geometric_exact = closed_form_geometric_asian(params);

    let n = pairs.len() as f64;
    let mean_y: f64 = pairs.iter().map(|(y, _)| y).sum::<f64>() / n;
    let mean_x: f64 = pairs.iter().map(|(_, x)| x).sum::<f64>() / n;

    let cov_xy: f64 = pairs.iter().map(|(y, x)| (y - mean_y) * (x - mean_x)).sum::<f64>() / (n - 1.0);
    let var_x: f64 = pairs.iter().map(|(_, x)| (x - mean_x).powi(2)).sum::<f64>() / (n - 1.0);

    let beta = if var_x > 0.0 { cov_xy / var_x } else { 0.0 };

    pairs
        .iter()
        .map(|(y, x)| y - beta * (x - geometric_exact))
        .collect()
}

pub fn simulate_importance_sampling(params: &OptionParams, num_paths: usize) -> Vec<f64> {
    let mu_shift = match params.style {
        OptionStyle::Call => params.volatility * 1.5,
        OptionStyle::Put => -params.volatility * 1.5,
    };

    let seeds: Vec<u64> = (0..num_paths).map(|i| i as u64).collect();

    seeds
        .par_iter()
        .map(|&seed| {
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
            let normals = generate_normal_samples(&mut rng, params.monitoring_points);

            let prices = prices_from_normals_shifted(params, &normals, mu_shift);
            let lr = likelihood_ratio(params, &normals, mu_shift);

            let avg = compute_average(&prices, params.average_type);
            let payoff = compute_payoff(avg, params);
            discount(payoff, params.risk_free_rate, params.time_to_maturity) * lr
        })
        .collect()
}

pub fn simulate_with_vr(
    params: &OptionParams,
    num_paths: usize,
    vr: VarianceReduction,
) -> Vec<f64> {
    match vr {
        VarianceReduction::None => super::simulation::simulate_plain(params, num_paths),
        VarianceReduction::Antithetic => simulate_antithetic(params, num_paths),
        VarianceReduction::ControlVariate => simulate_control_variate(params, num_paths),
        VarianceReduction::ImportanceSampling => simulate_importance_sampling(params, num_paths),
    }
}

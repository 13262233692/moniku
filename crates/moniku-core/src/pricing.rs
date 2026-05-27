use crate::types::{AverageType, OptionParams, OptionStyle};

pub fn compute_average(prices: &[f64], average_type: AverageType) -> f64 {
    match average_type {
        AverageType::Arithmetic => prices.iter().sum::<f64>() / prices.len() as f64,
        AverageType::Geometric => {
            let log_sum: f64 = prices.iter().map(|&p| p.max(f64::EPSILON).ln()).sum();
            (log_sum / prices.len() as f64).exp()
        }
    }
}

pub fn compute_payoff(average: f64, params: &OptionParams) -> f64 {
    match params.style {
        OptionStyle::Call => (average - params.strike).max(0.0),
        OptionStyle::Put => (params.strike - average).max(0.0),
    }
}

pub fn discount(payoff: f64, risk_free_rate: f64, time: f64) -> f64 {
    payoff * (-risk_free_rate * time).exp()
}

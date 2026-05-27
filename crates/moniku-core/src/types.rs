use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionStyle {
    Call,
    Put,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AverageType {
    Arithmetic,
    Geometric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VarianceReduction {
    None,
    Antithetic,
    ControlVariate,
    ImportanceSampling,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionParams {
    pub spot: f64,
    pub strike: f64,
    pub risk_free_rate: f64,
    pub volatility: f64,
    pub time_to_maturity: f64,
    pub style: OptionStyle,
    pub average_type: AverageType,
    pub monitoring_points: usize,
}

impl OptionParams {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        spot: f64,
        strike: f64,
        risk_free_rate: f64,
        volatility: f64,
        time_to_maturity: f64,
        style: OptionStyle,
        average_type: AverageType,
        monitoring_points: usize,
    ) -> Result<Self, String> {
        if spot <= 0.0 {
            return Err(format!("spot must be positive, got {}", spot));
        }
        if strike < 0.0 {
            return Err(format!("strike must be non-negative, got {}", strike));
        }
        if volatility < 0.0 {
            return Err(format!("volatility must be non-negative, got {}", volatility));
        }
        if time_to_maturity <= 0.0 {
            return Err(format!("time_to_maturity must be positive, got {}", time_to_maturity));
        }
        if monitoring_points == 0 {
            return Err("monitoring_points must be at least 1".to_string());
        }
        Ok(Self {
            spot,
            strike,
            risk_free_rate,
            volatility,
            time_to_maturity,
            style,
            average_type,
            monitoring_points,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub price: f64,
    pub standard_error: f64,
    pub confidence_interval_95: (f64, f64),
    pub num_paths: usize,
    pub average_type: AverageType,
    pub option_style: OptionStyle,
    pub variance_reduction: VarianceReduction,
}

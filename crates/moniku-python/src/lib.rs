#![allow(clippy::useless_conversion)]

use pyo3::prelude::*;

use moniku_core::{AverageType, MonteCarloEngine, OptionParams, OptionStyle, SimulationResult, VarianceReduction};

#[pyclass]
#[derive(Clone)]
struct PyOptionParams {
    inner: OptionParams,
}

#[pymethods]
impl PyOptionParams {
    #[new]
    #[allow(clippy::too_many_arguments)]
    #[pyo3(signature = (spot, strike, risk_free_rate, volatility, time_to_maturity, style="call", average_type="arithmetic", monitoring_points=252))]
    fn new(
        spot: f64,
        strike: f64,
        risk_free_rate: f64,
        volatility: f64,
        time_to_maturity: f64,
        style: &str,
        average_type: &str,
        monitoring_points: usize,
    ) -> PyResult<Self> {
        let opt_style = match style.to_lowercase().as_str() {
            "call" => OptionStyle::Call,
            "put" => OptionStyle::Put,
            _ => return Err(pyo3::exceptions::PyValueError::new_err(
                "style must be 'call' or 'put'",
            )),
        };
        let avg_type = match average_type.to_lowercase().as_str() {
            "arithmetic" => AverageType::Arithmetic,
            "geometric" => AverageType::Geometric,
            _ => return Err(pyo3::exceptions::PyValueError::new_err(
                "average_type must be 'arithmetic' or 'geometric'",
            )),
        };
        Ok(Self {
            inner: OptionParams::new(
                spot,
                strike,
                risk_free_rate,
                volatility,
                time_to_maturity,
                opt_style,
                avg_type,
                monitoring_points,
            )
            .map_err(pyo3::exceptions::PyValueError::new_err)?,
        })
    }

    #[getter]
    fn spot(&self) -> f64 {
        self.inner.spot
    }

    #[getter]
    fn strike(&self) -> f64 {
        self.inner.strike
    }

    #[getter]
    fn risk_free_rate(&self) -> f64 {
        self.inner.risk_free_rate
    }

    #[getter]
    fn volatility(&self) -> f64 {
        self.inner.volatility
    }

    #[getter]
    fn time_to_maturity(&self) -> f64 {
        self.inner.time_to_maturity
    }

    #[getter]
    fn style(&self) -> &str {
        match self.inner.style {
            OptionStyle::Call => "call",
            OptionStyle::Put => "put",
        }
    }

    #[getter]
    fn average_type(&self) -> &str {
        match self.inner.average_type {
            AverageType::Arithmetic => "arithmetic",
            AverageType::Geometric => "geometric",
        }
    }

    #[getter]
    fn monitoring_points(&self) -> usize {
        self.inner.monitoring_points
    }
}

#[pyclass]
struct PySimulationResult {
    inner: SimulationResult,
}

#[pymethods]
impl PySimulationResult {
    #[getter]
    fn price(&self) -> f64 {
        self.inner.price
    }

    #[getter]
    fn standard_error(&self) -> f64 {
        self.inner.standard_error
    }

    #[getter]
    fn confidence_interval_95(&self) -> (f64, f64) {
        self.inner.confidence_interval_95
    }

    #[getter]
    fn num_paths(&self) -> usize {
        self.inner.num_paths
    }

    #[getter]
    fn average_type(&self) -> &str {
        match self.inner.average_type {
            AverageType::Arithmetic => "arithmetic",
            AverageType::Geometric => "geometric",
        }
    }

    #[getter]
    fn option_style(&self) -> &str {
        match self.inner.option_style {
            OptionStyle::Call => "call",
            OptionStyle::Put => "put",
        }
    }

    #[getter]
    fn variance_reduction(&self) -> &str {
        match self.inner.variance_reduction {
            VarianceReduction::None => "none",
            VarianceReduction::Antithetic => "antithetic",
            VarianceReduction::ControlVariate => "control_variate",
            VarianceReduction::ImportanceSampling => "importance_sampling",
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "SimulationResult(price={:.6}, standard_error={:.6}, num_paths={}, average_type='{}', option_style='{}', variance_reduction='{}')",
            self.inner.price,
            self.inner.standard_error,
            self.inner.num_paths,
            self.average_type(),
            self.option_style(),
            self.variance_reduction(),
        )
    }
}

fn parse_vr(s: &str) -> PyResult<VarianceReduction> {
    match s.to_lowercase().as_str() {
        "none" => Ok(VarianceReduction::None),
        "antithetic" | "av" => Ok(VarianceReduction::Antithetic),
        "control_variate" | "cv" => Ok(VarianceReduction::ControlVariate),
        "importance_sampling" | "is" => Ok(VarianceReduction::ImportanceSampling),
        _ => Err(pyo3::exceptions::PyValueError::new_err(format!(
            "variance_reduction must be one of: none, antithetic (av), control_variate (cv), importance_sampling (is), got '{}'",
            s
        ))),
    }
}

#[pyfunction]
#[pyo3(signature = (params, num_paths=100000, variance_reduction="none"))]
fn price_asian_option(params: &PyOptionParams, num_paths: usize, variance_reduction: &str) -> PyResult<PySimulationResult> {
    let vr = parse_vr(variance_reduction)?;
    let result = MonteCarloEngine::simulate(&params.inner, num_paths, vr);
    Ok(PySimulationResult { inner: result })
}

#[pyfunction]
fn geometric_asian_exact(params: &PyOptionParams) -> f64 {
    moniku_core::closed_form_geometric_asian(&params.inner)
}

#[pymodule]
fn moniku_python(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyOptionParams>()?;
    m.add_class::<PySimulationResult>()?;
    m.add_function(wrap_pyfunction!(price_asian_option, m)?)?;
    m.add_function(wrap_pyfunction!(geometric_asian_exact, m)?)?;
    Ok(())
}

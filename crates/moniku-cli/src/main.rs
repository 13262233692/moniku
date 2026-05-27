use clap::Parser;
use moniku_core::{AverageType, MonteCarloEngine, OptionParams, OptionStyle, VarianceReduction};

#[derive(Parser, Debug)]
#[command(name = "moniku", version, about = "Monte Carlo simulation for Asian option pricing")]
struct Cli {
    #[arg(short = 's', long, default_value_t = 100.0)]
    spot: f64,

    #[arg(short = 'k', long, default_value_t = 100.0)]
    strike: f64,

    #[arg(short = 'r', long, default_value_t = 0.05)]
    rate: f64,

    #[arg(short = 'v', long, default_value_t = 0.2)]
    volatility: f64,

    #[arg(short = 't', long, default_value_t = 1.0)]
    maturity: f64,

    #[arg(short = 'y', long, default_value = "call")]
    style: String,

    #[arg(short = 'a', long, default_value = "arithmetic")]
    average: String,

    #[arg(short = 'n', long, default_value_t = 100_000)]
    paths: usize,

    #[arg(short = 'p', long, default_value_t = 252)]
    monitoring: usize,

    #[arg(short = 'z', long, default_value = "none")]
    variance_reduction: String,
}

fn parse_vr(s: &str) -> Result<VarianceReduction, String> {
    match s.to_lowercase().as_str() {
        "none" => Ok(VarianceReduction::None),
        "antithetic" | "av" => Ok(VarianceReduction::Antithetic),
        "control_variate" | "cv" => Ok(VarianceReduction::ControlVariate),
        "importance_sampling" | "is" => Ok(VarianceReduction::ImportanceSampling),
        _ => Err(format!(
            "variance_reduction must be one of: none, antithetic (av), control_variate (cv), importance_sampling (is), got '{}'",
            s
        )),
    }
}

fn main() {
    let cli = Cli::parse();

    let style = match cli.style.to_lowercase().as_str() {
        "call" => OptionStyle::Call,
        "put" => OptionStyle::Put,
        _ => {
            eprintln!("Error: style must be 'call' or 'put'");
            std::process::exit(1);
        }
    };

    let average_type = match cli.average.to_lowercase().as_str() {
        "arithmetic" => AverageType::Arithmetic,
        "geometric" => AverageType::Geometric,
        _ => {
            eprintln!("Error: average must be 'arithmetic' or 'geometric'");
            std::process::exit(1);
        }
    };

    let vr = match parse_vr(&cli.variance_reduction) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    let params = match OptionParams::new(
        cli.spot,
        cli.strike,
        cli.rate,
        cli.volatility,
        cli.maturity,
        style,
        average_type,
        cli.monitoring,
    ) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };

    let result = MonteCarloEngine::simulate(&params, cli.paths, vr);

    let vr_label = match vr {
        VarianceReduction::None => "None",
        VarianceReduction::Antithetic => "Antithetic Variates",
        VarianceReduction::ControlVariate => "Control Variate",
        VarianceReduction::ImportanceSampling => "Importance Sampling",
    };

    println!("=== Asian Option Pricing (Monte Carlo) ===");
    println!("  Spot:              {:.4}", cli.spot);
    println!("  Strike:            {:.4}", cli.strike);
    println!("  Risk-free rate:    {:.4}", cli.rate);
    println!("  Volatility:        {:.4}", cli.volatility);
    println!("  Time to maturity:  {:.4}", cli.maturity);
    println!("  Option style:      {:?}", style);
    println!("  Average type:      {:?}", average_type);
    println!("  Monitoring points: {}", cli.monitoring);
    println!("  Simulation paths:  {}", cli.paths);
    println!("  Variance reduction: {}", vr_label);
    println!("-------------------------------------------");
    println!("  Price:             {:.6}", result.price);
    println!("  Standard error:    {:.6}", result.standard_error);
    println!("  95% CI:            [{:.6}, {:.6}]",
        result.confidence_interval_95.0,
        result.confidence_interval_95.1,
    );
}

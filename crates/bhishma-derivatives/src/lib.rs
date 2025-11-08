//! Pure derivatives / FI pricing helpers (packages before services — docs/06).
//! Boundary uses decimal **strings**; Black-Scholes uses f64 internally (closed-form).

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DerivError {
    #[error("invalid decimal: {0}")]
    InvalidDecimal(String),
    #[error("invalid model: {0}")]
    InvalidModel(String),
}

fn parse_f64(s: &str) -> Result<f64, DerivError> {
    s.trim()
        .replace(',', "")
        .parse::<f64>()
        .map_err(|_| DerivError::InvalidDecimal(s.into()))
}

fn fmt_f64(v: f64) -> String {
    if !v.is_finite() {
        return "0".into();
    }
    let s = format!("{v:.8}");
    let s = s.trim_end_matches('0').trim_end_matches('.').to_owned();
    if s.is_empty() || s == "-" {
        "0".into()
    } else {
        s
    }
}

/// Standard normal CDF (Abramowitz & Stegun 26.2.17).
fn norm_cdf(x: f64) -> f64 {
    let a1 = 0.254829592;
    let a2 = -0.284496736;
    let a3 = 1.421413741;
    let a4 = -1.453152027;
    let a5 = 1.061405429;
    let p = 0.3275911;
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + p * x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();
    0.5 * (1.0 + sign * y)
}

fn norm_pdf(x: f64) -> f64 {
    (-0.5 * x * x).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlackScholesInput {
    pub spot: String,
    pub strike: String,
    /// Years to expiry, e.g. "0.25".
    pub time_years: String,
    pub rate: String,
    pub dividend_yield: String,
    pub volatility: String,
    /// "call" or "put"
    pub option_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlackScholesOutput {
    pub price: String,
    pub delta: String,
    pub gamma: String,
    pub vega: String,
    pub theta: String,
    pub rho: String,
    pub d1: String,
    pub d2: String,
}

pub fn black_scholes(input: &BlackScholesInput) -> Result<BlackScholesOutput, DerivError> {
    let s = parse_f64(&input.spot)?;
    let k = parse_f64(&input.strike)?;
    let t = parse_f64(&input.time_years)?;
    let r = parse_f64(&input.rate)?;
    let q = parse_f64(&input.dividend_yield)?;
    let vol = parse_f64(&input.volatility)?;
    let kind = input.option_type.trim().to_ascii_lowercase();

    if s <= 0.0 || k <= 0.0 || t <= 0.0 || vol <= 0.0 {
        return Err(DerivError::InvalidModel(
            "spot, strike, time_years, volatility must be positive".into(),
        ));
    }
    if kind != "call" && kind != "put" {
        return Err(DerivError::InvalidModel("option_type must be call or put".into()));
    }

    let sqrt_t = t.sqrt();
    let d1 = ((s / k).ln() + (r - q + 0.5 * vol * vol) * t) / (vol * sqrt_t);
    let d2 = d1 - vol * sqrt_t;
    let df_r = (-r * t).exp();
    let df_q = (-q * t).exp();
    let nd1 = norm_cdf(d1);
    let nd2 = norm_cdf(d2);
    let nmd1 = norm_cdf(-d1);
    let nmd2 = norm_cdf(-d2);
    let pdf = norm_pdf(d1);

    let (price, delta, rho) = if kind == "call" {
        let price = s * df_q * nd1 - k * df_r * nd2;
        let delta = df_q * nd1;
        let rho = k * t * df_r * nd2 / 100.0;
        (price, delta, rho)
    } else {
        let price = k * df_r * nmd2 - s * df_q * nmd1;
        let delta = -df_q * nmd1;
        let rho = -k * t * df_r * nmd2 / 100.0;
        (price, delta, rho)
    };

    let gamma = df_q * pdf / (s * vol * sqrt_t);
    let vega = s * df_q * pdf * sqrt_t / 100.0;
    let theta = if kind == "call" {
        (-(s * df_q * pdf * vol) / (2.0 * sqrt_t)
            - r * k * df_r * nd2
            + q * s * df_q * nd1)
            / 365.0
    } else {
        (-(s * df_q * pdf * vol) / (2.0 * sqrt_t)
            + r * k * df_r * nmd2
            - q * s * df_q * nmd1)
            / 365.0
    };

    Ok(BlackScholesOutput {
        price: fmt_f64(price),
        delta: fmt_f64(delta),
        gamma: fmt_f64(gamma),
        vega: fmt_f64(vega),
        theta: fmt_f64(theta),
        rho: fmt_f64(rho),
        d1: fmt_f64(d1),
        d2: fmt_f64(d2),
    })
}

/// Fixed coupon bond duration inputs (annual payments assumed for MVP).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BondDurationInput {
    pub face: String,
    pub coupon_rate: String,
    pub yield_rate: String,
    pub years_to_maturity: String,
    pub frequency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BondDurationOutput {
    pub dirty_price: String,
    pub macaulay_duration: String,
    pub modified_duration: String,
    pub convexity: String,
}

/// Implied vol via bisection on Black-Scholes price.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImpliedVolInput {
    pub spot: String,
    pub strike: String,
    pub time_years: String,
    pub rate: String,
    pub dividend_yield: String,
    pub option_price: String,
    pub option_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ImpliedVolOutput {
    pub implied_volatility: String,
    pub iterations: u32,
}

pub fn implied_volatility(input: &ImpliedVolInput) -> Result<ImpliedVolOutput, DerivError> {
    let target = parse_f64(&input.option_price)?;
    if target <= 0.0 {
        return Err(DerivError::InvalidModel("option_price must be positive".into()));
    }
    let mut lo = 1e-4;
    let mut hi = 5.0;
    let mut mid = 0.2;
    for i in 0..80 {
        mid = 0.5 * (lo + hi);
        let px = black_scholes(&BlackScholesInput {
            spot: input.spot.clone(),
            strike: input.strike.clone(),
            time_years: input.time_years.clone(),
            rate: input.rate.clone(),
            dividend_yield: input.dividend_yield.clone(),
            volatility: fmt_f64(mid),
            option_type: input.option_type.clone(),
        })?
        .price
        .parse::<f64>()
        .unwrap_or(0.0);
        if (px - target).abs() < 1e-6 {
            return Ok(ImpliedVolOutput {
                implied_volatility: fmt_f64(mid),
                iterations: i + 1,
            });
        }
        if px > target {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    Ok(ImpliedVolOutput {
        implied_volatility: fmt_f64(mid),
        iterations: 80,
    })
}

pub fn bond_duration(input: &BondDurationInput) -> Result<BondDurationOutput, DerivError> {
    let face = parse_f64(&input.face)?;
    let c = parse_f64(&input.coupon_rate)?;
    let y = parse_f64(&input.yield_rate)?;
    let years = parse_f64(&input.years_to_maturity)?;
    let freq = input
        .frequency
        .as_deref()
        .map(parse_f64)
        .transpose()?
        .unwrap_or(2.0);

    if face <= 0.0 || years <= 0.0 || freq <= 0.0 {
        return Err(DerivError::InvalidModel(
            "face, years_to_maturity, frequency must be positive".into(),
        ));
    }
    if y <= -0.99 {
        return Err(DerivError::InvalidModel("yield_rate invalid".into()));
    }

    let n = (years * freq).round() as i32;
    if n <= 0 || n > 600 {
        return Err(DerivError::InvalidModel("years/frequency out of range".into()));
    }
    let coupon = face * c / freq;
    let y_per = y / freq;

    let mut price = 0.0;
    let mut mac_weighted = 0.0;
    let mut conv = 0.0;
    for t in 1..=n {
        let df = 1.0 / (1.0 + y_per).powi(t);
        let cf = if t == n { coupon + face } else { coupon };
        let pv = cf * df;
        price += pv;
        let time_years = t as f64 / freq;
        mac_weighted += time_years * pv;
        conv += cf * df * (t as f64) * (t as f64 + 1.0) / (freq * freq);
    }

    if price <= 0.0 {
        return Err(DerivError::InvalidModel("price non-positive".into()));
    }
    let macaulay = mac_weighted / price;
    let modified = macaulay / (1.0 + y_per);
    let convexity = conv / (price * (1.0 + y_per).powi(2));

    Ok(BondDurationOutput {
        dirty_price: fmt_f64(price),
        macaulay_duration: fmt_f64(macaulay),
        modified_duration: fmt_f64(modified),
        convexity: fmt_f64(convexity),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bs_atm_call_positive() {
        let out = black_scholes(&BlackScholesInput {
            spot: "100".into(),
            strike: "100".into(),
            time_years: "1".into(),
            rate: "0.05".into(),
            dividend_yield: "0".into(),
            volatility: "0.2".into(),
            option_type: "call".into(),
        })
        .unwrap();
        let px = out.price.parse::<f64>().unwrap();
        assert!(px > 5.0 && px < 20.0);
        assert!(out.delta.parse::<f64>().unwrap() > 0.5);
    }

    #[test]
    fn bond_duration_smoke() {
        let out = bond_duration(&BondDurationInput {
            face: "100".into(),
            coupon_rate: "0.05".into(),
            yield_rate: "0.05".into(),
            years_to_maturity: "5".into(),
            frequency: Some("2".into()),
        })
        .unwrap();
        let price = out.dirty_price.parse::<f64>().unwrap();
        assert!((price - 100.0).abs() < 0.5);
        assert!(out.macaulay_duration.parse::<f64>().unwrap() > 0.0);
    }

    #[test]
    fn implied_vol_roundtrip() {
        let bs = black_scholes(&BlackScholesInput {
            spot: "100".into(),
            strike: "100".into(),
            time_years: "1".into(),
            rate: "0.05".into(),
            dividend_yield: "0".into(),
            volatility: "0.25".into(),
            option_type: "call".into(),
        })
        .unwrap();
        let iv = implied_volatility(&ImpliedVolInput {
            spot: "100".into(),
            strike: "100".into(),
            time_years: "1".into(),
            rate: "0.05".into(),
            dividend_yield: "0".into(),
            option_price: bs.price,
            option_type: "call".into(),
        })
        .unwrap();
        assert!((iv.implied_volatility.parse::<f64>().unwrap() - 0.25).abs() < 0.01);
    }
}

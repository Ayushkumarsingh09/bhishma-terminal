//! Pure valuation engines (packages before services — docs/06).
//! Money inputs/outputs are decimal **strings** at the API boundary; engines use scaled i128 micros.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One micro = 1e-6 currency unit.
const SCALE: i128 = 1_000_000;

#[derive(Debug, Error)]
pub enum ValuationError {
    #[error("invalid decimal: {0}")]
    InvalidDecimal(String),
    #[error("invalid model: {0}")]
    InvalidModel(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcfInput {
    /// Explicit projected free cash flows (decimal strings).
    pub fcf: Vec<String>,
    /// WACC as decimal fraction string, e.g. "0.09"
    pub wacc: String,
    /// Perpetual growth, e.g. "0.025"
    pub terminal_growth: String,
    /// Net debt to subtract (decimal string). Use "0" if none.
    pub net_debt: String,
    /// Shares outstanding (not money) — plain decimal string.
    pub shares: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DcfOutput {
    pub enterprise_value: String,
    pub equity_value: String,
    pub value_per_share: String,
    pub terminal_value: String,
    pub pv_explicit: String,
    pub pv_terminal: String,
}

pub fn parse_decimal(s: &str) -> Result<i128, ValuationError> {
    let t = s.trim().replace(',', "");
    if t.is_empty() {
        return Err(ValuationError::InvalidDecimal(s.into()));
    }
    let neg = t.starts_with('-');
    let t = t.trim_start_matches('+').trim_start_matches('-');
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() > 2 {
        return Err(ValuationError::InvalidDecimal(s.into()));
    }
    let whole: i128 = parts[0]
        .parse()
        .map_err(|_| ValuationError::InvalidDecimal(s.into()))?;
    let frac = if parts.len() == 2 {
        let mut f = parts[1].to_owned();
        if f.len() > 6 {
            f.truncate(6);
        }
        while f.len() < 6 {
            f.push('0');
        }
        f.parse::<i128>()
            .map_err(|_| ValuationError::InvalidDecimal(s.into()))?
    } else {
        0
    };
    let v = whole * SCALE + frac;
    Ok(if neg { -v } else { v })
}

pub fn format_decimal(v: i128) -> String {
    let neg = v < 0;
    let v = v.abs();
    let whole = v / SCALE;
    let frac = v % SCALE;
    let mut out = format!("{whole}.{frac:06}");
    // trim trailing zeros but keep at least 2 decimals for money readability
    while out.ends_with('0') && out.chars().rev().nth(2) != Some('.') {
        out.pop();
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

/// Gordon growth terminal value on last FCF: FCF_n * (1+g) / (wacc - g)
pub fn dcf_gordon(input: &DcfInput) -> Result<DcfOutput, ValuationError> {
    if input.fcf.is_empty() {
        return Err(ValuationError::InvalidModel("fcf required".into()));
    }
    let wacc = parse_decimal(&input.wacc)?;
    let g = parse_decimal(&input.terminal_growth)?;
    if wacc <= g {
        return Err(ValuationError::InvalidModel("wacc must exceed terminal growth".into()));
    }
    let net_debt = parse_decimal(&input.net_debt)?;
    let shares = parse_decimal(&input.shares)?;
    if shares <= 0 {
        return Err(ValuationError::InvalidModel("shares must be positive".into()));
    }

    let mut pv_explicit: i128 = 0;
    let mut last_fcf = 0i128;
    for (i, f) in input.fcf.iter().enumerate() {
        let fcf = parse_decimal(f)?;
        last_fcf = fcf;
        let year = (i + 1) as i32;
        pv_explicit += discount(fcf, wacc, year)?;
    }

    // TV = FCF_n*(1+g)/(wacc-g)
    let one_plus_g = SCALE + g;
    let numer = mul_div(last_fcf, one_plus_g, SCALE)?;
    let denom = wacc - g;
    let terminal_value = mul_div(numer, SCALE, denom)?;
    let n = input.fcf.len() as i32;
    let pv_terminal = discount(terminal_value, wacc, n)?;

    let enterprise_value = pv_explicit + pv_terminal;
    let equity_value = enterprise_value - net_debt;
    let value_per_share = mul_div(equity_value, SCALE, shares)?;

    Ok(DcfOutput {
        enterprise_value: format_decimal(enterprise_value),
        equity_value: format_decimal(equity_value),
        value_per_share: format_decimal(value_per_share),
        terminal_value: format_decimal(terminal_value),
        pv_explicit: format_decimal(pv_explicit),
        pv_terminal: format_decimal(pv_terminal),
    })
}

fn discount(cf: i128, wacc: i128, year: i32) -> Result<i128, ValuationError> {
    // PV = CF / (1+wacc)^year
    let one_plus = SCALE + wacc;
    let mut denom = SCALE;
    for _ in 0..year {
        denom = mul_div(denom, one_plus, SCALE)?;
    }
    mul_div(cf, SCALE, denom)
}

fn mul_div(a: i128, b: i128, d: i128) -> Result<i128, ValuationError> {
    if d == 0 {
        return Err(ValuationError::InvalidModel("division by zero".into()));
    }
    Ok(a.saturating_mul(b) / d)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompPeer {
    pub ticker: String,
    pub enterprise_value: String,
    pub revenue: String,
    pub ebitda: Option<String>,
    pub net_income: Option<String>,
    pub equity_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompRow {
    pub ticker: String,
    pub ev_revenue: Option<String>,
    pub ev_ebitda: Option<String>,
    pub pe: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CompsOutput {
    pub peers: Vec<CompRow>,
    pub median_ev_revenue: Option<String>,
    pub median_ev_ebitda: Option<String>,
    pub median_pe: Option<String>,
}

pub fn trading_comps(peers: &[CompPeer]) -> Result<CompsOutput, ValuationError> {
    if peers.is_empty() {
        return Err(ValuationError::InvalidModel("peers required".into()));
    }
    let mut rows = Vec::new();
    let mut ev_rev = Vec::new();
    let mut ev_ebitda = Vec::new();
    let mut pe_vals = Vec::new();

    for p in peers {
        let ev = parse_decimal(&p.enterprise_value)?;
        let rev = parse_decimal(&p.revenue)?;
        let ev_r = if rev > 0 {
            let v = mul_div(ev, SCALE, rev)?;
            ev_rev.push(v);
            Some(format_decimal(v))
        } else {
            None
        };
        let ev_e = if let Some(eb) = &p.ebitda {
            let ebitda = parse_decimal(eb)?;
            if ebitda > 0 {
                let v = mul_div(ev, SCALE, ebitda)?;
                ev_ebitda.push(v);
                Some(format_decimal(v))
            } else {
                None
            }
        } else {
            None
        };
        let pe = match (&p.equity_value, &p.net_income) {
            (Some(eq), Some(ni)) => {
                let equity = parse_decimal(eq)?;
                let income = parse_decimal(ni)?;
                if income > 0 {
                    let v = mul_div(equity, SCALE, income)?;
                    pe_vals.push(v);
                    Some(format_decimal(v))
                } else {
                    None
                }
            }
            _ => None,
        };
        rows.push(CompRow {
            ticker: p.ticker.clone(),
            ev_revenue: ev_r,
            ev_ebitda: ev_e,
            pe,
        });
    }

    Ok(CompsOutput {
        peers: rows,
        median_ev_revenue: median_fmt(&mut ev_rev),
        median_ev_ebitda: median_fmt(&mut ev_ebitda),
        median_pe: median_fmt(&mut pe_vals),
    })
}

fn median_fmt(vals: &mut [i128]) -> Option<String> {
    if vals.is_empty() {
        return None;
    }
    vals.sort_unstable();
    let mid = vals.len() / 2;
    let m = if vals.len() % 2 == 1 {
        vals[mid]
    } else {
        (vals[mid - 1] + vals[mid]) / 2
    };
    Some(format_decimal(m))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensitivityRequest {
    pub base: DcfInput,
    /// WACC scenarios (fraction strings).
    pub waccs: Vec<String>,
    /// Terminal growth scenarios.
    pub growths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SensitivityCell {
    pub wacc: String,
    pub terminal_growth: String,
    pub value_per_share: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SensitivityOutput {
    pub cells: Vec<SensitivityCell>,
}

pub fn dcf_sensitivity(req: &SensitivityRequest) -> Result<SensitivityOutput, ValuationError> {
    if req.waccs.is_empty() || req.growths.is_empty() {
        return Err(ValuationError::InvalidModel("waccs and growths required".into()));
    }
    if req.waccs.len() * req.growths.len() > 100 {
        return Err(ValuationError::InvalidModel("sensitivity grid too large (max 100)".into()));
    }
    let mut cells = Vec::new();
    for w in &req.waccs {
        for g in &req.growths {
            let mut input = req.base.clone();
            input.wacc = w.clone();
            input.terminal_growth = g.clone();
            match dcf_gordon(&input) {
                Ok(out) => cells.push(SensitivityCell {
                    wacc: w.clone(),
                    terminal_growth: g.clone(),
                    value_per_share: Some(out.value_per_share),
                    error: None,
                }),
                Err(e) => cells.push(SensitivityCell {
                    wacc: w.clone(),
                    terminal_growth: g.clone(),
                    value_per_share: None,
                    error: Some(e.to_string()),
                }),
            }
        }
    }
    Ok(SensitivityOutput { cells })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn golden_simple_dcf() {
        // 2y FCF 100,100; wacc 10%; g 2%; net debt 50; shares 10
        let out = dcf_gordon(&DcfInput {
            fcf: vec!["100".into(), "100".into()],
            wacc: "0.10".into(),
            terminal_growth: "0.02".into(),
            net_debt: "50".into(),
            shares: "10".into(),
        })
        .unwrap();

        // Hand-check (approx):
        // TV = 100*1.02/(0.10-0.02)=1275
        // PV_fcf1=90.909090, PV_fcf2=82.644628, PV_TV=1053.719008
        // EV≈1227.272727; Equity≈1177.272727; /share≈117.727273
        assert_eq!(&out.terminal_value[..6], "1275.0");
        assert!(out.enterprise_value.starts_with("1227."));
        assert!(out.value_per_share.starts_with("117."));
    }

    #[test]
    fn rejects_wacc_le_g() {
        let err = dcf_gordon(&DcfInput {
            fcf: vec!["1".into()],
            wacc: "0.02".into(),
            terminal_growth: "0.02".into(),
            net_debt: "0".into(),
            shares: "1".into(),
        });
        assert!(err.is_err());
    }

    #[test]
    fn comps_median_ev_revenue() {
        let out = trading_comps(&[
            CompPeer {
                ticker: "A".into(),
                enterprise_value: "200".into(),
                revenue: "100".into(),
                ebitda: Some("50".into()),
                net_income: Some("20".into()),
                equity_value: Some("180".into()),
            },
            CompPeer {
                ticker: "B".into(),
                enterprise_value: "300".into(),
                revenue: "100".into(),
                ebitda: Some("60".into()),
                net_income: Some("30".into()),
                equity_value: Some("250".into()),
            },
        ])
        .unwrap();
        assert!(out.median_ev_revenue.as_ref().unwrap().starts_with("2.5"));
    }

    #[test]
    fn sensitivity_grid_size() {
        let out = dcf_sensitivity(&SensitivityRequest {
            base: DcfInput {
                fcf: vec!["100".into()],
                wacc: "0.10".into(),
                terminal_growth: "0.02".into(),
                net_debt: "0".into(),
                shares: "10".into(),
            },
            waccs: vec!["0.09".into(), "0.10".into()],
            growths: vec!["0.01".into(), "0.02".into()],
        })
        .unwrap();
        assert_eq!(out.cells.len(), 4);
        assert!(out.cells.iter().any(|c| c.value_per_share.is_some()));
    }
}

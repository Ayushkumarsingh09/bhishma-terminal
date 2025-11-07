//! Pure corporate finance engines (packages before services — docs/06).
//! Money / rates / shares use decimal **strings** at the boundary.

use serde::{Deserialize, Serialize};
use thiserror::Error;

const SCALE: i128 = 1_000_000;

#[derive(Debug, Error)]
pub enum CorpfinError {
    #[error("invalid decimal: {0}")]
    InvalidDecimal(String),
    #[error("invalid model: {0}")]
    InvalidModel(String),
}

fn parse_decimal(s: &str) -> Result<i128, CorpfinError> {
    let t = s.trim().replace(',', "");
    if t.is_empty() {
        return Err(CorpfinError::InvalidDecimal(s.into()));
    }
    let neg = t.starts_with('-');
    let t = t.trim_start_matches('+').trim_start_matches('-');
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() > 2 {
        return Err(CorpfinError::InvalidDecimal(s.into()));
    }
    let whole: i128 = parts[0]
        .parse()
        .map_err(|_| CorpfinError::InvalidDecimal(s.into()))?;
    let frac = if parts.len() == 2 {
        let mut f = parts[1].to_owned();
        if f.len() > 6 {
            f.truncate(6);
        }
        while f.len() < 6 {
            f.push('0');
        }
        f.parse::<i128>()
            .map_err(|_| CorpfinError::InvalidDecimal(s.into()))?
    } else {
        0
    };
    let v = whole * SCALE + frac;
    Ok(if neg { -v } else { v })
}

fn format_decimal(v: i128) -> String {
    let neg = v < 0;
    let v = v.abs();
    let whole = v / SCALE;
    let frac = v % SCALE;
    let mut out = format!("{whole}.{frac:06}");
    while out.ends_with('0') && out.chars().rev().nth(2) != Some('.') {
        out.pop();
    }
    if neg {
        format!("-{out}")
    } else {
        out
    }
}

fn mul_div(a: i128, b: i128, denom: i128) -> Result<i128, CorpfinError> {
    if denom == 0 {
        return Err(CorpfinError::InvalidModel("division by zero".into()));
    }
    Ok(a.saturating_mul(b) / denom)
}

/// Accretion / dilution (cash + stock consideration).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccretionInput {
    pub acquirer_net_income: String,
    pub acquirer_shares: String,
    pub target_net_income: String,
    /// Equity purchase consideration (currency).
    pub offer_value: String,
    /// Fraction of consideration paid in stock, e.g. "0.40".
    pub stock_pct: String,
    /// Acquirer share price used to size stock issuance.
    pub acquirer_share_price: String,
    /// Pre-tax synergies (annual).
    pub synergies: String,
    /// Tax rate on synergies / interest, e.g. "0.25".
    pub tax_rate: String,
    /// Pre-tax interest rate on cash-financed debt, e.g. "0.05".
    pub debt_interest_rate: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AccretionOutput {
    pub acquirer_eps: String,
    pub combined_net_income: String,
    pub new_shares_issued: String,
    pub combined_shares: String,
    pub pro_forma_eps: String,
    /// (pf_eps - acquirer_eps) / acquirer_eps
    pub accretion_pct: String,
    pub accretive: bool,
    pub cash_financed: String,
    pub after_tax_interest: String,
}

pub fn accretion_dilution(input: &AccretionInput) -> Result<AccretionOutput, CorpfinError> {
    let acq_ni = parse_decimal(&input.acquirer_net_income)?;
    let acq_shares = parse_decimal(&input.acquirer_shares)?;
    let tgt_ni = parse_decimal(&input.target_net_income)?;
    let offer = parse_decimal(&input.offer_value)?;
    let stock_pct = parse_decimal(&input.stock_pct)?;
    let price = parse_decimal(&input.acquirer_share_price)?;
    let synergies = parse_decimal(&input.synergies)?;
    let tax = parse_decimal(&input.tax_rate)?;
    let rate = parse_decimal(&input.debt_interest_rate)?;

    if acq_shares <= 0 || price <= 0 {
        return Err(CorpfinError::InvalidModel(
            "acquirer_shares and acquirer_share_price must be positive".into(),
        ));
    }
    if stock_pct < 0 || stock_pct > SCALE {
        return Err(CorpfinError::InvalidModel(
            "stock_pct must be in [0,1]".into(),
        ));
    }
    if tax < 0 || tax >= SCALE {
        return Err(CorpfinError::InvalidModel("tax_rate must be in [0,1)".into()));
    }

    let acquirer_eps = mul_div(acq_ni, SCALE, acq_shares)?;
    let stock_value = mul_div(offer, stock_pct, SCALE)?;
    let cash_financed = offer - stock_value;
    let new_shares = mul_div(stock_value, SCALE, price)?;
    let combined_shares = acq_shares + new_shares;

    let after_tax_syn = mul_div(synergies, SCALE - tax, SCALE)?;
    let pretax_interest = mul_div(cash_financed, rate, SCALE)?;
    let after_tax_interest = mul_div(pretax_interest, SCALE - tax, SCALE)?;

    let combined_ni = acq_ni + tgt_ni + after_tax_syn - after_tax_interest;
    let pf_eps = mul_div(combined_ni, SCALE, combined_shares)?;
    let accretion_pct = if acquirer_eps == 0 {
        0
    } else {
        mul_div(pf_eps - acquirer_eps, SCALE, acquirer_eps)?
    };

    Ok(AccretionOutput {
        acquirer_eps: format_decimal(acquirer_eps),
        combined_net_income: format_decimal(combined_ni),
        new_shares_issued: format_decimal(new_shares),
        combined_shares: format_decimal(combined_shares),
        pro_forma_eps: format_decimal(pf_eps),
        accretion_pct: format_decimal(accretion_pct),
        accretive: pf_eps >= acquirer_eps,
        cash_financed: format_decimal(cash_financed),
        after_tax_interest: format_decimal(after_tax_interest),
    })
}

/// Simplified LBO: entry EV, debt/equity split, hold period, exit multiple.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LboInput {
    pub entry_ebitda: String,
    pub entry_multiple: String,
    /// Debt raised at entry (currency).
    pub entry_debt: String,
    pub hold_years: String,
    /// Annual EBITDA growth rate, e.g. "0.05".
    pub ebitda_growth: String,
    /// Annual debt paydown (currency).
    pub annual_debt_paydown: String,
    pub exit_multiple: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LboYearRow {
    pub year: i32,
    pub ebitda: String,
    pub debt: String,
    pub net_debt_paydown: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LboOutput {
    pub entry_enterprise_value: String,
    pub entry_equity: String,
    pub exit_ebitda: String,
    pub exit_enterprise_value: String,
    pub exit_debt: String,
    pub exit_equity: String,
    pub moic: String,
    pub irr: String,
    pub hold_years: String,
    pub schedule: Vec<LboYearRow>,
}

pub fn lbo_simple(input: &LboInput) -> Result<LboOutput, CorpfinError> {
    let ebitda0 = parse_decimal(&input.entry_ebitda)?;
    let entry_mult = parse_decimal(&input.entry_multiple)?;
    let entry_debt = parse_decimal(&input.entry_debt)?;
    let years = parse_decimal(&input.hold_years)?;
    let g = parse_decimal(&input.ebitda_growth)?;
    let paydown = parse_decimal(&input.annual_debt_paydown)?;
    let exit_mult = parse_decimal(&input.exit_multiple)?;

    if ebitda0 <= 0 || entry_mult <= 0 || exit_mult <= 0 {
        return Err(CorpfinError::InvalidModel(
            "ebitda and multiples must be positive".into(),
        ));
    }
    if years <= 0 {
        return Err(CorpfinError::InvalidModel("hold_years must be positive".into()));
    }

    let entry_ev = mul_div(ebitda0, entry_mult, SCALE)?;
    if entry_debt > entry_ev {
        return Err(CorpfinError::InvalidModel(
            "entry_debt exceeds entry enterprise value".into(),
        ));
    }
    let entry_equity = entry_ev - entry_debt;

    // Exit EBITDA ≈ EBITDA0 * (1+g)^n  (integer years rounded from micros)
    let n_years = (years / SCALE) as i32;
    if n_years <= 0 || n_years > 40 {
        return Err(CorpfinError::InvalidModel(
            "hold_years must be between 1 and 40".into(),
        ));
    }
    let mut exit_ebitda = ebitda0;
    let one_plus_g = SCALE + g;
    for _ in 0..n_years {
        exit_ebitda = mul_div(exit_ebitda, one_plus_g, SCALE)?;
    }

    let mut schedule = Vec::new();
    let mut debt = entry_debt;
    let mut ebitda = ebitda0;
    let one_plus_g = SCALE + g;
    for y in 1..=n_years {
        ebitda = mul_div(ebitda, one_plus_g, SCALE)?;
        let paid = paydown.min(debt);
        debt -= paid;
        schedule.push(LboYearRow {
            year: y,
            ebitda: format_decimal(ebitda),
            debt: format_decimal(debt),
            net_debt_paydown: format_decimal(paid),
        });
    }
    let exit_ebitda = ebitda;
    let exit_ev = mul_div(exit_ebitda, exit_mult, SCALE)?;
    let exit_debt = debt;
    let exit_equity = exit_ev - exit_debt;
    if entry_equity <= 0 {
        return Err(CorpfinError::InvalidModel("entry equity must be positive".into()));
    }
    let moic = mul_div(exit_equity, SCALE, entry_equity)?;

    // IRR ≈ MOIC^(1/n) - 1 via Newton on (1+r)^n = moic (scaled).
    let irr = approx_irr(moic, n_years)?;

    Ok(LboOutput {
        entry_enterprise_value: format_decimal(entry_ev),
        entry_equity: format_decimal(entry_equity),
        exit_ebitda: format_decimal(exit_ebitda),
        exit_enterprise_value: format_decimal(exit_ev),
        exit_debt: format_decimal(exit_debt),
        exit_equity: format_decimal(exit_equity),
        moic: format_decimal(moic),
        irr: format_decimal(irr),
        hold_years: format_decimal(years),
        schedule,
    })
}

/// Fairness-opinion *inputs pack* (not a legal fairness opinion).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FairnessInputs {
    pub acquirer_ticker: String,
    pub target_ticker: String,
    pub offer_value: String,
    pub accretion: AccretionOutput,
    pub notes: Vec<String>,
}

pub fn fairness_inputs_pack(
    acquirer_ticker: &str,
    target_ticker: &str,
    offer_value: &str,
    accretion_input: &AccretionInput,
) -> Result<FairnessInputs, CorpfinError> {
    let accretion = accretion_dilution(accretion_input)?;
    Ok(FairnessInputs {
        acquirer_ticker: acquirer_ticker.into(),
        target_ticker: target_ticker.into(),
        offer_value: offer_value.into(),
        accretion,
        notes: vec![
            "INPUTS PACK ONLY — not a fairness opinion or legal advice.".into(),
            "Verify all figures against system-of-record statements and market data.".into(),
            "Banker judgment, board process, and counsel review are out of scope.".into(),
        ],
    })
}

fn approx_irr(moic: i128, n: i32) -> Result<i128, CorpfinError> {
    if moic <= 0 {
        return Ok(0);
    }
    // Binary search r in [-0.5, 2.0] such that (1+r)^n ≈ moic
    let mut lo = -SCALE / 2;
    let mut hi = 2 * SCALE;
    for _ in 0..64 {
        let mid = (lo + hi) / 2;
        let growth = pow_one_plus(mid, n)?;
        if growth < moic {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok((lo + hi) / 2)
}

fn pow_one_plus(r: i128, n: i32) -> Result<i128, CorpfinError> {
    let mut v = SCALE;
    let base = SCALE + r;
    for _ in 0..n {
        v = mul_div(v, base, SCALE)?;
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accretion_stock_deal_smoke() {
        let out = accretion_dilution(&AccretionInput {
            acquirer_net_income: "1000".into(),
            acquirer_shares: "100".into(),
            target_net_income: "200".into(),
            offer_value: "2000".into(),
            stock_pct: "1".into(),
            acquirer_share_price: "50".into(),
            synergies: "0".into(),
            tax_rate: "0.25".into(),
            debt_interest_rate: "0.05".into(),
        })
        .unwrap();
        // stand-alone EPS = 10; new shares = 40; combined NI = 1200; pf EPS = 1200/140 ≈ 8.57 → dilutive
        assert!(!out.accretive);
        assert!(out.pro_forma_eps.parse::<f64>().unwrap() < 10.0);
    }

    #[test]
    fn lbo_moic_positive() {
        let out = lbo_simple(&LboInput {
            entry_ebitda: "100".into(),
            entry_multiple: "10".into(),
            entry_debt: "600".into(),
            hold_years: "5".into(),
            ebitda_growth: "0.05".into(),
            annual_debt_paydown: "40".into(),
            exit_multiple: "10".into(),
        })
        .unwrap();
        assert!(out.moic.parse::<f64>().unwrap() > 1.0);
        assert!(out.irr.parse::<f64>().unwrap() > 0.0);
        assert_eq!(out.schedule.len(), 5);
    }
}

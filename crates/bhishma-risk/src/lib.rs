//! Pure risk engines (packages before services — docs/06).
//! Inputs/outputs use decimal **strings** at the boundary.

use serde::{Deserialize, Serialize};
use thiserror::Error;

const SCALE: i128 = 1_000_000;

#[derive(Debug, Error)]
pub enum RiskError {
    #[error("invalid decimal: {0}")]
    InvalidDecimal(String),
    #[error("invalid model: {0}")]
    InvalidModel(String),
}

fn parse_decimal(s: &str) -> Result<i128, RiskError> {
    let t = s.trim().replace(',', "");
    if t.is_empty() {
        return Err(RiskError::InvalidDecimal(s.into()));
    }
    let neg = t.starts_with('-');
    let t = t.trim_start_matches('+').trim_start_matches('-');
    let parts: Vec<&str> = t.split('.').collect();
    if parts.len() > 2 {
        return Err(RiskError::InvalidDecimal(s.into()));
    }
    let whole: i128 = parts[0]
        .parse()
        .map_err(|_| RiskError::InvalidDecimal(s.into()))?;
    let frac = if parts.len() == 2 {
        let mut f = parts[1].to_owned();
        if f.len() > 6 {
            f.truncate(6);
        }
        while f.len() < 6 {
            f.push('0');
        }
        f.parse::<i128>()
            .map_err(|_| RiskError::InvalidDecimal(s.into()))?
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionInput {
    pub ticker: String,
    /// Market value (decimal string).
    pub market_value: String,
    /// Daily returns series (decimal fractions, e.g. "-0.012").
    pub daily_returns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalVarInput {
    pub positions: Vec<PositionInput>,
    /// Confidence as fraction string, e.g. "0.95" or "0.99".
    pub confidence: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistoricalVarOutput {
    pub portfolio_value: String,
    pub var_abs: String,
    pub var_pct: String,
    pub confidence: String,
    pub observations: usize,
}

/// Historical VaR from portfolio P&L path built from position return series.
pub fn historical_var(input: &HistoricalVarInput) -> Result<HistoricalVarOutput, RiskError> {
    if input.positions.is_empty() {
        return Err(RiskError::InvalidModel("positions required".into()));
    }
    let conf = parse_decimal(&input.confidence)?;
    if conf <= 0 || conf >= SCALE {
        return Err(RiskError::InvalidModel("confidence must be in (0,1)".into()));
    }

    let mut total_mv = 0i128;
    let mut series: Vec<(i128, Vec<i128>)> = Vec::new();
    let mut n = usize::MAX;

    for p in &input.positions {
        let mv = parse_decimal(&p.market_value)?;
        if mv < 0 {
            return Err(RiskError::InvalidModel("market_value must be non-negative".into()));
        }
        total_mv += mv;
        let rets = p
            .daily_returns
            .iter()
            .map(|r| parse_decimal(r))
            .collect::<Result<Vec<_>, _>>()?;
        if rets.is_empty() {
            return Err(RiskError::InvalidModel(format!(
                "daily_returns required for {}",
                p.ticker
            )));
        }
        n = n.min(rets.len());
        series.push((mv, rets));
    }

    if total_mv == 0 {
        return Err(RiskError::InvalidModel("portfolio market value is zero".into()));
    }
    if n == 0 || n == usize::MAX {
        return Err(RiskError::InvalidModel("no overlapping return history".into()));
    }

    let mut pnl: Vec<i128> = Vec::with_capacity(n);
    for t in 0..n {
        let mut day = 0i128;
        for (mv, rets) in &series {
            day += mv.saturating_mul(rets[t]) / SCALE;
        }
        pnl.push(day);
    }
    pnl.sort_unstable();

    let alpha = SCALE - conf;
    let idx = ((alpha.saturating_mul(n as i128)) / SCALE) as usize;
    let idx = idx.min(n.saturating_sub(1));
    let var_pnl = pnl[idx];
    let var_abs = (-var_pnl).max(0);
    let var_pct = var_abs.saturating_mul(SCALE) / total_mv;

    Ok(HistoricalVarOutput {
        portfolio_value: format_decimal(total_mv),
        var_abs: format_decimal(var_abs),
        var_pct: format_decimal(var_pct),
        confidence: input.confidence.clone(),
        observations: n,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressScenario {
    pub name: String,
    /// Shock applied to each position return, e.g. "-0.10" = -10%.
    pub shock: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StressInput {
    pub positions: Vec<PositionInput>,
    pub scenarios: Vec<StressScenario>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StressRow {
    pub scenario: String,
    pub pnl: String,
    pub portfolio_value_after: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StressOutput {
    pub portfolio_value: String,
    pub rows: Vec<StressRow>,
}

pub fn stress_test(input: &StressInput) -> Result<StressOutput, RiskError> {
    if input.positions.is_empty() || input.scenarios.is_empty() {
        return Err(RiskError::InvalidModel("positions and scenarios required".into()));
    }
    let mut total = 0i128;
    let mut mvs = Vec::new();
    for p in &input.positions {
        let mv = parse_decimal(&p.market_value)?;
        total += mv;
        mvs.push(mv);
    }
    let mut rows = Vec::new();
    for sc in &input.scenarios {
        let shock = parse_decimal(&sc.shock)?;
        let mut pnl = 0i128;
        for mv in &mvs {
            pnl += mv.saturating_mul(shock) / SCALE;
        }
        rows.push(StressRow {
            scenario: sc.name.clone(),
            pnl: format_decimal(pnl),
            portfolio_value_after: format_decimal(total + pnl),
        });
    }
    Ok(StressOutput {
        portfolio_value: format_decimal(total),
        rows,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HoldingWeight {
    pub ticker: String,
    pub market_value: String,
    pub weight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetWeight {
    pub ticker: String,
    pub weight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalanceInput {
    pub holdings: Vec<HoldingWeight>,
    /// Equal-weight if omitted.
    pub target_weights: Option<Vec<TargetWeight>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RebalanceTrade {
    pub ticker: String,
    pub current_weight: String,
    pub target_weight: String,
    pub trade_value: String,
    pub side: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RebalanceOutput {
    pub portfolio_value: String,
    pub trades: Vec<RebalanceTrade>,
}

/// Suggest trades to reach target weights (default: equal weight).
pub fn rebalance_suggestions(input: &RebalanceInput) -> Result<RebalanceOutput, RiskError> {
    if input.holdings.is_empty() {
        return Err(RiskError::InvalidModel("holdings required".into()));
    }
    let mut total = 0i128;
    let mut rows: Vec<(String, i128)> = Vec::new();
    for h in &input.holdings {
        let mv = parse_decimal(&h.market_value)?;
        if mv < 0 {
            return Err(RiskError::InvalidModel("market_value must be non-negative".into()));
        }
        total += mv;
        rows.push((h.ticker.clone(), mv));
    }
    if total <= 0 {
        return Err(RiskError::InvalidModel("portfolio market value is zero".into()));
    }

    let n = rows.len() as i128;
    let equal = SCALE / n;
    let targets: Vec<(String, i128)> = if let Some(tw) = &input.target_weights {
        let mut map = std::collections::HashMap::new();
        for t in tw {
            map.insert(t.ticker.to_ascii_uppercase(), parse_decimal(&t.weight)?);
        }
        rows.iter()
            .map(|(t, _)| {
                let w = map.get(&t.to_ascii_uppercase()).copied().unwrap_or(equal);
                (t.clone(), w)
            })
            .collect()
    } else {
        rows.iter().map(|(t, _)| (t.clone(), equal)).collect()
    };

    let mut trades = Vec::new();
    for ((ticker, mv), (_, tw)) in rows.iter().zip(targets.iter()) {
        let cur_w = mv.saturating_mul(SCALE) / total;
        let target_mv = total.saturating_mul(*tw) / SCALE;
        let trade = target_mv - mv;
        let side = if trade > 0 {
            "buy"
        } else if trade < 0 {
            "sell"
        } else {
            "hold"
        };
        trades.push(RebalanceTrade {
            ticker: ticker.clone(),
            current_weight: format_decimal(cur_w),
            target_weight: format_decimal(*tw),
            trade_value: format_decimal(trade),
            side: side.into(),
        });
    }

    Ok(RebalanceOutput {
        portfolio_value: format_decimal(total),
        trades,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn historical_var_smoke() {
        let out = historical_var(&HistoricalVarInput {
            confidence: "0.95".into(),
            positions: vec![PositionInput {
                ticker: "AAPL".into(),
                market_value: "100".into(),
                daily_returns: vec![
                    "0.01".into(),
                    "-0.02".into(),
                    "0.00".into(),
                    "-0.05".into(),
                    "0.03".into(),
                    "-0.01".into(),
                    "0.02".into(),
                    "-0.04".into(),
                    "0.01".into(),
                    "-0.03".into(),
                ],
            }],
        })
        .unwrap();
        assert_eq!(out.observations, 10);
        assert!(out.var_abs.parse::<f64>().unwrap() >= 0.0);
    }

    #[test]
    fn stress_minus_ten() {
        let out = stress_test(&StressInput {
            positions: vec![PositionInput {
                ticker: "X".into(),
                market_value: "1000".into(),
                daily_returns: vec![],
            }],
            scenarios: vec![StressScenario {
                name: "Equity -10%".into(),
                shock: "-0.10".into(),
            }],
        })
        .unwrap();
        assert!(out.rows[0].pnl.starts_with("-100"));
        assert!(out.rows[0].portfolio_value_after.starts_with("900"));
    }

    #[test]
    fn rebalance_equal_weight() {
        let out = rebalance_suggestions(&RebalanceInput {
            holdings: vec![
                HoldingWeight {
                    ticker: "A".into(),
                    market_value: "800".into(),
                    weight: "0.8".into(),
                },
                HoldingWeight {
                    ticker: "B".into(),
                    market_value: "200".into(),
                    weight: "0.2".into(),
                },
            ],
            target_weights: None,
        })
        .unwrap();
        assert_eq!(out.trades.len(), 2);
        assert_eq!(out.trades[0].side, "sell");
        assert_eq!(out.trades[1].side, "buy");
    }
}

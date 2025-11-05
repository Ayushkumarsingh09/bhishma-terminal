//! Instrument identifiers — see docs/07_DATA_PLANES_AND_SOURCES.md §3.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// Internal primary key for a tradable instrument (UUID v7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InstrumentId(pub Uuid);

impl InstrumentId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
}

impl fmt::Display for InstrumentId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Display / user-input symbol (e.g. `AAPL`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ticker(pub String);

impl Ticker {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Ticker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// ISO 10383 Market Identifier Code (e.g. `XNAS`, `XNYS`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ExchangeMic(pub String);

impl ExchangeMic {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ExchangeMic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

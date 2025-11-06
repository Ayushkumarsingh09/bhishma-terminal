//! Market data ports and demo/sandbox adapters (M2).
//!
//! Live vendor adapters plug into the same ports; see docs/07.

mod adapter;
mod error;
mod live;
mod port;
mod sandbox;
mod types;

pub use adapter::DemoMarketDataAdapter;
pub use error::MarketDataError;
pub use live::{LiveHttpConfig, LiveMarketDataAdapter};
pub use port::MarketDataPort;
pub use sandbox::{SandboxHttpConfig, SandboxMarketDataAdapter};
pub use types::{OhlcBar, Quote};

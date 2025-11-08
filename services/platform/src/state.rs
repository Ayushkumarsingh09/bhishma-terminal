use std::sync::Arc;

use bhishma_common::{AuthUser, DataPlane};
use bhishma_market::MarketDataPort;
use metrics_exporter_prometheus::PrometheusHandle;
use sqlx::PgPool;

use crate::{
    config::Config,
    entitlements::{self, PRODUCT_MARKET_QUOTES_LIVE},
    error::AppResult,
    object_store::ObjectStoreHandle,
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub config: Config,
    pub metrics: PrometheusHandle,
    pub market_demo: Arc<dyn MarketDataPort>,
    pub market_sandbox: Arc<dyn MarketDataPort>,
    pub market_live: Arc<dyn MarketDataPort>,
    pub sandbox_http_enabled: bool,
    pub live_http_enabled: bool,
    pub objects: ObjectStoreHandle,
}

pub enum MarketAccess<'a> {
    Granted {
        port: &'a Arc<dyn MarketDataPort>,
        source: &'static str,
    },
    Denied {
        notice: String,
    },
}

impl AppState {
    pub async fn market_access(&self, user: &AuthUser) -> AppResult<MarketAccess<'_>> {
        match user.data_plane {
            DataPlane::Demo => Ok(MarketAccess::Granted {
                port: &self.market_demo,
                source: "demo_quotes",
            }),
            DataPlane::Sandbox => Ok(MarketAccess::Granted {
                port: &self.market_sandbox,
                source: if self.sandbox_http_enabled {
                    "sandbox_http"
                } else {
                    "sandbox_delayed_demo"
                },
            }),
            DataPlane::Live => {
                let entitled = entitlements::org_has_entitlement(
                    &self.db,
                    user.org_id,
                    PRODUCT_MARKET_QUOTES_LIVE,
                )
                .await?;
                if !entitled {
                    return Ok(MarketAccess::Denied {
                        notice: market_plane_notice(DataPlane::Live, "none"),
                    });
                }
                if !self.live_http_enabled {
                    return Ok(MarketAccess::Denied {
                        notice: "LIVE entitled but BHISHMA_LIVE_MARKET_BASE_URL/API_KEY not configured — refusing silent fake quotes.".into(),
                    });
                }
                Ok(MarketAccess::Granted {
                    port: &self.market_live,
                    source: "live_http",
                })
            }
        }
    }

    /// Legacy helper: returns port when granted for simple call sites.
    pub fn market_for(&self, plane: DataPlane) -> Option<&Arc<dyn MarketDataPort>> {
        match plane {
            DataPlane::Demo => Some(&self.market_demo),
            DataPlane::Sandbox => Some(&self.market_sandbox),
            DataPlane::Live => Some(&self.market_live),
        }
    }
}

pub fn market_plane_notice(plane: DataPlane, source: &str) -> String {
    match plane {
        DataPlane::Demo => "DEMO data plane — curated seed corpus. Not live market data.".into(),
        DataPlane::Sandbox => {
            if source == "sandbox_http" {
                "SANDBOX data plane — vendor HTTP quotes (delayed/evaluation). Not entitled live redistribution."
                    .into()
            } else {
                "SANDBOX data plane — delayed demo seed (15m). Set BHISHMA_SANDBOX_MARKET_BASE_URL + API_KEY for vendor HTTP."
                    .into()
            }
        }
        DataPlane::Live => {
            if source == "live_http" {
                "LIVE data plane — entitled vendor HTTP quotes.".into()
            } else {
                "LIVE data plane — market quotes require org entitlement `market.quotes.live` and vendor secrets; no seed/fake quotes are served.".into()
            }
        }
    }
}

pub fn market_source_for(plane: DataPlane, sandbox_http: bool, live_http: bool) -> &'static str {
    match plane {
        DataPlane::Demo => "demo_quotes",
        DataPlane::Sandbox if sandbox_http => "sandbox_http",
        DataPlane::Sandbox => "sandbox_delayed_demo",
        DataPlane::Live if live_http => "live_http",
        DataPlane::Live => "none",
    }
}

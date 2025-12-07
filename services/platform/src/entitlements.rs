//! Org product entitlements for live-plane gating.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;

pub const PRODUCT_MARKET_QUOTES_LIVE: &str = "market.quotes.live";

pub async fn org_has_entitlement(
    db: &PgPool,
    org_id: Uuid,
    product_key: &str,
) -> AppResult<bool> {
    let enabled = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT enabled
        FROM org_entitlements
        WHERE org_id = $1 AND product_key = $2
        "#,
    )
    .bind(org_id)
    .bind(product_key)
    .fetch_optional(db)
    .await?;
    Ok(enabled.unwrap_or(false))
}

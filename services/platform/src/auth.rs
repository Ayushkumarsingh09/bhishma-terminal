use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use bhishma_common::{AuthUser, Claims, DataPlane};
use chrono::Utc;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use uuid::Uuid;

use crate::{
    config::Config,
    error::{AppError, AppResult},
    state::AppState,
};

pub fn issue_token(cfg: &Config, user: &AuthUser) -> AppResult<String> {
    let now = Utc::now().timestamp();
    let claims = Claims {
        sub: user.id.to_string(),
        org_id: user.org_id.to_string(),
        email: user.email.clone(),
        roles: user.roles.clone(),
        data_plane: user.data_plane.as_str().to_string(),
        exp: now + cfg.jwt_ttl_secs,
        iat: now,
        iss: cfg.jwt_issuer.clone(),
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()),
    )
    .map_err(AppError::from)
}

pub fn decode_token(cfg: &Config, token: &str) -> AppResult<Claims> {
    let mut validation = Validation::default();
    validation.set_issuer(&[cfg.jwt_issuer.clone()]);
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(cfg.jwt_secret.as_bytes()),
        &validation,
    )?;
    Ok(data.claims)
}

pub fn claims_to_user(claims: &Claims) -> AppResult<AuthUser> {
    let id = Uuid::parse_str(&claims.sub).map_err(|_| AppError::unauthorized())?;
    let org_id = Uuid::parse_str(&claims.org_id).map_err(|_| AppError::unauthorized())?;
    let data_plane = DataPlane::parse(&claims.data_plane).ok_or_else(AppError::unauthorized)?;
    Ok(AuthUser {
        id,
        org_id,
        email: claims.email.clone(),
        display_name: String::new(),
        roles: claims.roles.clone(),
        data_plane,
    })
}

pub struct AuthContext(pub AuthUser);

impl FromRequestParts<AppState> for AuthContext {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(AppError::unauthorized)?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or_else(AppError::unauthorized)?;
        let mut user = if token.starts_with("bhishma_sk_") {
            resolve_api_key(state, token).await?
        } else {
            let claims = decode_token(&state.config, token)?;
            claims_to_user(&claims)?
        };
        // Enrich display_name from DB when available
        if let Ok(row) = sqlx::query_scalar::<_, String>(
            "SELECT display_name FROM users WHERE id = $1 AND is_active = TRUE",
        )
        .bind(user.id)
        .fetch_one(&state.db)
        .await
        {
            user.display_name = row;
        }
        Ok(AuthContext(user))
    }
}

async fn resolve_api_key(state: &AppState, key: &str) -> AppResult<AuthUser> {
    let prefix: String = key.chars().take(16).collect();
    let rows = sqlx::query(
        r#"
        SELECT k.id, k.key_hash, k.user_id, u.org_id, u.email, u.display_name, o.data_plane
        FROM api_keys k
        JOIN users u ON u.id = k.user_id AND u.is_active = TRUE
        JOIN organizations o ON o.id = u.org_id
        WHERE k.key_prefix = $1 AND k.revoked_at IS NULL
        "#,
    )
    .bind(&prefix)
    .fetch_all(&state.db)
    .await?;

    for row in rows {
        use sqlx::Row;
        let hash: String = row.get("key_hash");
        if bcrypt::verify(key, &hash).unwrap_or(false) {
            let user_id: Uuid = row.get("user_id");
            let org_id: Uuid = row.get("org_id");
            let roles = sqlx::query_scalar::<_, String>(
                r#"
                SELECT r.name FROM roles r
                JOIN user_roles ur ON ur.role_id = r.id
                WHERE ur.user_id = $1
                ORDER BY r.name
                "#,
            )
            .bind(user_id)
            .fetch_all(&state.db)
            .await?;
            let plane_str: String = row.get("data_plane");
            let data_plane = DataPlane::parse(&plane_str).unwrap_or(DataPlane::Demo);
            let key_id: Uuid = row.get("id");
            let _ = sqlx::query("UPDATE api_keys SET last_used_at = NOW() WHERE id = $1")
                .bind(key_id)
                .execute(&state.db)
                .await;
            return Ok(AuthUser {
                id: user_id,
                org_id,
                email: row.get("email"),
                display_name: row.get("display_name"),
                roles,
                data_plane,
            });
        }
    }
    Err(AppError::unauthorized())
}

pub fn require_role(user: &AuthUser, role: &str) -> AppResult<()> {
    if user.roles.iter().any(|r| r == role || r == "Admin") {
        Ok(())
    } else {
        Err(AppError::forbidden())
    }
}

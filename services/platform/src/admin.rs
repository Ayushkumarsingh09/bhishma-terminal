//! M7 admin — users, roles, feature flags, API keys.

use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, post},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use uuid::Uuid;

use crate::{
    auth::{AuthContext, require_role},
    error::{AppError, AppResult},
    state::AppState,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/admin/users", get(list_users))
        .route("/api/v1/admin/roles", get(list_roles))
        .route("/api/v1/admin/feature-flags", get(list_flags).patch(patch_flag))
        .route("/api/v1/admin/api-keys", get(list_api_keys).post(create_api_key))
        .route("/api/v1/admin/api-keys/{id}/revoke", post(revoke_api_key))
}

#[derive(Serialize)]
struct AdminUserRow {
    id: Uuid,
    email: String,
    display_name: String,
    roles: Vec<String>,
    is_active: bool,
}

async fn list_users(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<Vec<AdminUserRow>>> {
    require_role(&user, "Admin")?;
    let rows = sqlx::query(
        r#"
        SELECT u.id, u.email, u.display_name, u.is_active,
               COALESCE(array_agg(r.name ORDER BY r.name) FILTER (WHERE r.name IS NOT NULL), '{}') AS roles
        FROM users u
        LEFT JOIN user_roles ur ON ur.user_id = u.id
        LEFT JOIN roles r ON r.id = ur.role_id
        WHERE u.org_id = $1
        GROUP BY u.id
        ORDER BY u.email
        "#,
    )
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(
        rows.into_iter()
            .map(|r| AdminUserRow {
                id: r.get("id"),
                email: r.get("email"),
                display_name: r.get("display_name"),
                roles: r.get("roles"),
                is_active: r.get("is_active"),
            })
            .collect(),
    ))
}

#[derive(Serialize)]
struct RoleDto {
    id: Uuid,
    name: String,
    description: String,
}

async fn list_roles(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<Vec<RoleDto>>> {
    require_role(&user, "Admin")?;
    let rows = sqlx::query("SELECT id, name, description FROM roles ORDER BY name")
        .fetch_all(&state.db)
        .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| RoleDto {
                id: r.get("id"),
                name: r.get("name"),
                description: r.get("description"),
            })
            .collect(),
    ))
}

#[derive(Serialize)]
struct FlagDto {
    id: Uuid,
    key: String,
    enabled: bool,
    description: String,
}

async fn list_flags(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<Vec<FlagDto>>> {
    require_role(&user, "Admin")?;
    let rows = sqlx::query(
        r#"
        SELECT id, key, enabled, description
        FROM feature_flags
        WHERE org_id = $1 OR org_id IS NULL
        ORDER BY key
        "#,
    )
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| FlagDto {
                id: r.get("id"),
                key: r.get("key"),
                enabled: r.get("enabled"),
                description: r.get("description"),
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
struct PatchFlagBody {
    key: String,
    enabled: bool,
}

async fn patch_flag(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<PatchFlagBody>,
) -> AppResult<Json<FlagDto>> {
    require_role(&user, "Admin")?;
    let key = body.key.trim();
    if key.is_empty() {
        return Err(AppError::bad_request("key required"));
    }
    let row = sqlx::query(
        r#"
        UPDATE feature_flags
        SET enabled = $3
        WHERE key = $1 AND (org_id = $2 OR org_id IS NULL)
        RETURNING id, key, enabled, description
        "#,
    )
    .bind(key)
    .bind(user.org_id)
    .bind(body.enabled)
    .fetch_optional(&state.db)
    .await?
    .ok_or_else(|| AppError::not_found("feature flag not found"))?;

    sqlx::query(
        r#"
        INSERT INTO audit_logs (id, org_id, user_id, action, resource, metadata)
        VALUES ($1, $2, $3, 'admin.flag.patch', $4, $5)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(user.org_id)
    .bind(user.id)
    .bind(key)
    .bind(serde_json::json!({ "enabled": body.enabled }))
    .execute(&state.db)
    .await?;

    Ok(Json(FlagDto {
        id: row.get("id"),
        key: row.get("key"),
        enabled: row.get("enabled"),
        description: row.get("description"),
    }))
}

#[derive(Serialize)]
struct ApiKeyDto {
    id: Uuid,
    name: String,
    key_prefix: String,
    scopes: Vec<String>,
    created_at: DateTime<Utc>,
    last_used_at: Option<DateTime<Utc>>,
    revoked_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
struct CreatedApiKey {
    #[serde(flatten)]
    meta: ApiKeyDto,
    /// Shown once at creation.
    secret: String,
}

async fn list_api_keys(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
) -> AppResult<Json<Vec<ApiKeyDto>>> {
    require_role(&user, "Admin")?;
    let rows = sqlx::query(
        r#"
        SELECT id, name, key_prefix, scopes, created_at, last_used_at, revoked_at
        FROM api_keys
        WHERE org_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user.org_id)
    .fetch_all(&state.db)
    .await?;
    Ok(Json(
        rows.into_iter()
            .map(|r| ApiKeyDto {
                id: r.get("id"),
                name: r.get("name"),
                key_prefix: r.get("key_prefix"),
                scopes: r.get("scopes"),
                created_at: r.get("created_at"),
                last_used_at: r.try_get("last_used_at").ok(),
                revoked_at: r.try_get("revoked_at").ok(),
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
struct CreateKeyBody {
    name: String,
    scopes: Option<Vec<String>>,
}

async fn create_api_key(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Json(body): Json<CreateKeyBody>,
) -> AppResult<Json<CreatedApiKey>> {
    require_role(&user, "Admin")?;
    let name = body.name.trim();
    if name.is_empty() {
        return Err(AppError::bad_request("name required"));
    }
    let scopes = body
        .scopes
        .unwrap_or_else(|| vec!["read".into()])
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>();
    if scopes.is_empty() {
        return Err(AppError::bad_request("scopes required"));
    }

    let id = Uuid::now_v7();
    let secret = format!("bhishma_sk_{}", id.simple());
    let prefix: String = secret.chars().take(16).collect();
    let hash = bcrypt::hash(&secret, 8).map_err(|e| AppError::internal(e.to_string()))?;

    let row = sqlx::query(
        r#"
        INSERT INTO api_keys (id, org_id, user_id, name, key_prefix, key_hash, scopes)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, key_prefix, scopes, created_at, last_used_at, revoked_at
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .bind(user.id)
    .bind(name)
    .bind(&prefix)
    .bind(&hash)
    .bind(&scopes)
    .fetch_one(&state.db)
    .await?;

    sqlx::query(
        r#"
        INSERT INTO audit_logs (id, org_id, user_id, action, resource, metadata)
        VALUES ($1, $2, $3, 'admin.api_key.create', $4, '{}'::jsonb)
        "#,
    )
    .bind(Uuid::now_v7())
    .bind(user.org_id)
    .bind(user.id)
    .bind(&prefix)
    .execute(&state.db)
    .await?;

    Ok(Json(CreatedApiKey {
        meta: ApiKeyDto {
            id: row.get("id"),
            name: row.get("name"),
            key_prefix: row.get("key_prefix"),
            scopes: row.get("scopes"),
            created_at: row.get("created_at"),
            last_used_at: row.try_get("last_used_at").ok(),
            revoked_at: row.try_get("revoked_at").ok(),
        },
        secret,
    }))
}

async fn revoke_api_key(
    State(state): State<AppState>,
    AuthContext(user): AuthContext,
    Path(id): Path<Uuid>,
) -> AppResult<Json<serde_json::Value>> {
    require_role(&user, "Admin")?;
    let n = sqlx::query(
        r#"
        UPDATE api_keys SET revoked_at = NOW()
        WHERE id = $1 AND org_id = $2 AND revoked_at IS NULL
        "#,
    )
    .bind(id)
    .bind(user.org_id)
    .execute(&state.db)
    .await?
    .rows_affected();
    if n == 0 {
        return Err(AppError::not_found("api key not found or already revoked"));
    }
    Ok(Json(serde_json::json!({ "ok": true })))
}

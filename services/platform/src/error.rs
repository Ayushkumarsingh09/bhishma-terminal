use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

#[derive(Debug)]
pub struct AppError {
    pub status: StatusCode,
    pub message: String,
    pub extensions: Option<Value>,
}

impl AppError {
    pub fn unauthorized() -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            message: "unauthorized".into(),
            extensions: None,
        }
    }

    pub fn forbidden() -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            message: "forbidden".into(),
            extensions: None,
        }
    }

    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: msg.into(),
            extensions: None,
        }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: msg.into(),
            extensions: None,
        }
    }

    pub fn conflict(msg: impl Into<String>, extensions: Value) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            message: msg.into(),
            extensions: Some(extensions),
        }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: msg.into(),
            extensions: None,
        }
    }
}

impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self {
        tracing::error!(error = %value, "database error");
        Self::internal("database error")
    }
}

impl From<jsonwebtoken::errors::Error> for AppError {
    fn from(value: jsonwebtoken::errors::Error) -> Self {
        tracing::warn!(error = %value, "jwt error");
        Self::unauthorized()
    }
}

impl From<bhishma_market::MarketDataError> for AppError {
    fn from(value: bhishma_market::MarketDataError) -> Self {
        tracing::error!(error = %value, "market data error");
        match value {
            bhishma_market::MarketDataError::Database(_) => Self::internal("database error"),
            bhishma_market::MarketDataError::Http(msg) => Self::internal(msg),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let mut body = json!({
            "type": "about:blank",
            "title": self.status.canonical_reason().unwrap_or("error"),
            "status": self.status.as_u16(),
            "detail": self.message,
        });
        if let Some(ext) = self.extensions {
            if let Some(obj) = body.as_object_mut() {
                if let Some(ext_obj) = ext.as_object() {
                    for (k, v) in ext_obj {
                        obj.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (self.status, Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;

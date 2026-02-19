//! JWT auth extractor: read Bearer token, verify, attach claims.

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use std::sync::Arc;

use crate::auth::{decode_jwt, Claims};
use crate::config::Config;

/// Authenticated user (JWT claims). Use as an extractor on protected routes.
#[derive(Debug, Clone)]
pub struct AuthUser(pub Claims);

impl AuthUser {
    pub fn sub(&self) -> &str {
        &self.0.sub
    }
    pub fn roles(&self) -> &[String] {
        &self.0.roles
    }
    pub fn has_role(&self, role: &str) -> bool {
        self.0.roles.iter().any(|r| r == role)
    }
}

/// JWT secret and auth config. Stored in AppState for the AuthUser extractor.
#[derive(Clone)]
pub struct AuthState {
    pub jwt_secret: Vec<u8>,
}

impl AuthState {
    pub fn from_config(config: &Config) -> Option<Self> {
        let secret = config.jwt_secret()?;
        Some(AuthState {
            jwt_secret: secret.into_bytes(),
        })
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    AuthState: FromRef<S>,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let auth_state = AuthState::from_ref(state);
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| unauth("missing Authorization header"))?;
        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or_else(|| unauth("expected Bearer <token>"))?;
        let claims =
            decode_jwt(auth_state.jwt_secret.as_slice(), token).map_err(|_| unauth("invalid or expired token"))?;
        Ok(AuthUser(claims))
    }
}

fn unauth(msg: &'static str) -> Response {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": msg })),
    )
        .into_response()
}

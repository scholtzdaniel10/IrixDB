//! Auth HTTP routes: signup, signin.

use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::auth::{encode_jwt, hash_password, verify_password};
use crate::server::auth_extractor::AuthState;
use crate::server::AppState;

const USERS_COLLECTION: &str = "_users";
const JWT_EXP_SECS: i64 = 86400 * 7; // 7 days

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/signup", post(signup))
        .route("/signin", post(signin))
}

#[derive(Debug, Deserialize)]
struct SignupBody {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct SigninBody {
    email: String,
    password: String,
}

async fn signup(
    State(state): State<Arc<AppState>>,
    Json(body): Json<SignupBody>,
) -> impl IntoResponse {
    if state.auth.jwt_secret.is_empty() {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({"error": "auth not configured (set IRIX_JWT_SECRET or auth.jwt_secret)"}))).into_response();
    }
    let secret = state.auth.jwt_secret.as_slice();
    let email = body.email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "invalid email"}))).into_response();
    }
    if body.password.len() < 8 {
        return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "password must be at least 8 characters"}))).into_response();
    }
    let password_hash = match hash_password(&body.password) {
        Ok(h) => h,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    };
    let doc = serde_json::json!({
        "id": email,
        "email": email,
        "password_hash": password_hash,
        "roles": ["user"]
    });
    let doc = irix_db::Document::new(doc);
    let mut store = state.store.write().await;
    let col = store.collection(USERS_COLLECTION);
    if col.get(&email).is_some() {
        return (StatusCode::CONFLICT, Json(serde_json::json!({"error": "email already registered"}))).into_response();
    }
    match store.insert_document(USERS_COLLECTION, doc) {
        Ok(_) => {}
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
    let token = encode_jwt(secret, &email, vec!["user".into()], JWT_EXP_SECS).unwrap();
    (StatusCode::CREATED, Json(serde_json::json!({ "token": token }))).into_response()
}

async fn signin(
    State(state): State<Arc<AppState>>,
    Json(body): Json<SigninBody>,
) -> impl IntoResponse {
    if state.auth.jwt_secret.is_empty() {
        return (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({"error": "auth not configured"}))).into_response();
    }
    let secret = state.auth.jwt_secret.as_slice();
    let email = body.email.trim().to_lowercase();
    let store = state.store.read().await;
    let col = match store.get_collection(USERS_COLLECTION) {
        Some(c) => c,
        None => return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "invalid email or password"}))).into_response(),
    };
    let doc = match col.get(&email) {
        Some(d) => d,
        None => return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "invalid email or password"}))).into_response(),
    };
    let hash = doc.as_value().get("password_hash").and_then(|v| v.as_str()).unwrap_or("");
    if !verify_password(&body.password, hash).unwrap_or(false) {
        return (StatusCode::UNAUTHORIZED, Json(serde_json::json!({"error": "invalid email or password"}))).into_response();
    }
    let roles: Vec<String> = doc
        .as_value()
        .get("roles")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_else(|| vec!["user".into()]);
    let token = encode_jwt(secret, &email, roles, JWT_EXP_SECS).unwrap();
    (StatusCode::OK, Json(serde_json::json!({ "token": token }))).into_response()
}

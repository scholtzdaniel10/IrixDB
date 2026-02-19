//! HTTP routes: health (public), collection CRUD (JWT + RBAC).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
    Json, Router,
};
use irix_db::Document;
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::RwLock;

use super::auth_extractor::AuthUser;
use super::AppState;

/// Query params for list (pagination).
#[derive(Debug, Deserialize, Default)]
pub struct ListQuery {
    #[serde(default)]
    pub limit: Option<usize>,
    #[serde(default)]
    pub offset: Option<usize>,
}

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 500;
const USERS_COLLECTION: &str = "_users";

/// Public health check (no auth).
pub async fn health_route() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}

/// Protected collection routes; require valid JWT. RBAC: _users only for admin.
pub fn protected_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/collections/:name/documents", get(list_documents).post(insert_document))
        .route(
            "/collections/:name/documents/:id",
            get(get_document).put(upsert_document).delete(delete_document),
        )
}

fn rbac_forbid_collection(user: &AuthUser, collection: &str) -> Option<axum::response::Response> {
    if collection == USERS_COLLECTION && !user.has_role("admin") {
        return Some(
            (StatusCode::FORBIDDEN, Json(serde_json::json!({"error": "admin only"})))
                .into_response(),
        );
    }
    None
}

async fn list_documents(
    user: AuthUser,
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Query(q): Query<ListQuery>,
) -> impl IntoResponse {
    if let Some(r) = rbac_forbid_collection(&user, &name) {
        return r;
    }
    let limit = q
        .limit
        .unwrap_or(DEFAULT_LIMIT)
        .min(MAX_LIMIT)
        .max(1);
    let offset = q.offset.unwrap_or(0);

    let store = state.store.read().await;
    let col = match store.get_collection(&name) {
        Some(c) => c,
        None => return (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "collection not found"}))).into_response(),
    };
    let items: Vec<(String, Document)> = col.list(limit, offset);
    let total = col.len();

    #[derive(serde::Serialize)]
    struct ListResponse {
        data: Vec<serde_json::Value>,
        total: usize,
        limit: usize,
        offset: usize,
    }
    let data = items
        .into_iter()
        .map(|(id, doc)| {
            let mut v = doc.as_value().clone();
            if let Some(obj) = v.as_object_mut() {
                obj.insert("_id".to_string(), serde_json::Value::String(id));
            }
            v
        })
        .collect();

    Json(ListResponse {
        data,
        total,
        limit,
        offset,
    })
}

async fn get_document(
    user: AuthUser,
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Some(r) = rbac_forbid_collection(&user, &name) {
        return r;
    }
    let store = state.store.read().await;
    let col = match store.get_collection(&name) {
        Some(c) => c,
        None => return (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "collection not found"}))).into_response(),
    };
    match col.get(&id) {
        Some(doc) => (StatusCode::OK, Json(doc.as_value().clone())).into_response(),
        None => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "document not found"}))).into_response(),
    }
}

async fn insert_document(
    user: AuthUser,
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    if let Some(r) = rbac_forbid_collection(&user, &name) {
        return r;
    }
    let mut payload = payload;
    let obj = match payload.as_object_mut() {
        Some(o) => o,
        None => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "body must be a JSON object"}))).into_response(),
    };
    let id = obj
        .get("id")
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    obj.insert("id".to_string(), serde_json::Value::String(id.clone()));
    let doc = Document::new(payload);
    let mut store = state.store.write().await;
    match store.insert_document(&name, doc) {
        Ok(_) => (StatusCode::CREATED, Json(serde_json::json!({ "id": id }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
}

async fn upsert_document(
    user: AuthUser,
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    if let Some(r) = rbac_forbid_collection(&user, &name) {
        return r;
    }
    let mut payload = payload;
    let obj = match payload.as_object_mut() {
        Some(o) => {
            o.insert("id".to_string(), serde_json::Value::String(id.clone()));
            payload
        }
        None => return (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": "body must be a JSON object"}))).into_response(),
    };
    let doc = Document::new(obj);
    let mut store = state.store.write().await;
    match store.insert_document(&name, doc) {
        Ok(_) => (StatusCode::OK, Json(serde_json::json!({ "id": id }))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
}

async fn delete_document(
    user: AuthUser,
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> impl IntoResponse {
    if let Some(r) = rbac_forbid_collection(&user, &name) {
        return r;
    }
    let mut store = state.store.write().await;
    match store.remove_document(&name, &id) {
        Ok(Some(_)) => (StatusCode::NO_CONTENT, ()).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "document not found"}))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
}

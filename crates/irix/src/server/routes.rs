//! HTTP routes: collection CRUD, health.
//! No auth in this skeleton; RBAC will wrap these later.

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

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(health))
        .route("/collections/:name/documents", get(list_documents).post(insert_document))
        .route(
            "/collections/:name/documents/:id",
            get(get_document).put(upsert_document).delete(delete_document),
        )
}

async fn health() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn list_documents(
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Query(q): Query<ListQuery>,
) -> impl IntoResponse {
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
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> impl IntoResponse {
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
    State(state): State<Arc<AppState>>,
    Path(name): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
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
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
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
    State(state): State<Arc<AppState>>,
    Path((name, id)): Path<(String, String)>,
) -> impl IntoResponse {
    let mut store = state.store.write().await;
    match store.remove_document(&name, &id) {
        Ok(Some(_)) => (StatusCode::NO_CONTENT, ()).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, Json(serde_json::json!({"error": "document not found"}))).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(serde_json::json!({"error": e.to_string()}))).into_response(),
    }
}

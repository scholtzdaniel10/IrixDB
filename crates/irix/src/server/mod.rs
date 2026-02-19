//! HTTP server and WebSocket realtime (stub).
//! Routes: CRUD on collections; auth and realtime to be wired later.

use crate::config::Config;
use axum::Router;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;

mod routes;

/// Shared app state for HTTP handlers.
pub struct AppState {
    pub config: Config,
    pub store: Arc<RwLock<irix_db::Store>>,
}

pub async fn run(config: Config) -> anyhow::Result<()> {
    let bind = config.bind_addr("127.0.0.1:4123");
    let store = irix_db::Store::open(config.data_dir().as_path())?;
    let state = Arc::new(AppState {
        config: config.clone(),
        store: Arc::new(RwLock::new(store)),
    });
    tracing::info!("IrixDB listening on http://{}", bind);
    serve(bind, state).await
}

pub async fn run_dev(config: Config) -> anyhow::Result<()> {
    let bind = config.bind_addr("127.0.0.1:4123");
    let store = irix_db::Store::open(config.data_dir().as_path())?;
    let state = Arc::new(AppState {
        config: config.clone(),
        store: Arc::new(RwLock::new(store)),
    });
    tracing::info!("IrixDB dev server on http://{}", bind);
    serve(bind, state).await
}

async fn serve(bind: String, state: Arc<AppState>) -> anyhow::Result<()> {
    let app: Router = routes::router()
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = TcpListener::bind(&bind).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

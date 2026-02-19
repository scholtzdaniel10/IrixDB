//! HTTP server: CRUD, auth routes, JWT-protected access.

use crate::config::Config;
use crate::server::auth_extractor::AuthState;
use axum::Router;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::trace::TraceLayer;

mod auth_extractor;
mod auth_routes;
mod routes;

/// Shared app state for HTTP handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub store: Arc<RwLock<irix_db::Store>>,
    pub auth: AuthState,
}

impl AppState {
    fn new(config: Config, store: irix_db::Store) -> Self {
        let auth = AuthState::from_config(&config).unwrap_or_else(|| AuthState {
            jwt_secret: vec![],
        });
        AppState {
            config,
            store: Arc::new(RwLock::new(store)),
            auth,
        }
    }
}

impl axum::extract::FromRef<AppState> for AuthState {
    fn from_ref(state: &AppState) -> &AuthState {
        &state.auth
    }
}

impl axum::extract::FromRef<std::sync::Arc<AppState>> for AuthState {
    fn from_ref(state: &std::sync::Arc<AppState>) -> &AuthState {
        &state.auth
    }
}

pub async fn run(config: Config) -> anyhow::Result<()> {
    let bind = config.bind_addr("127.0.0.1:4123");
    let store = irix_db::Store::open(config.data_dir().as_path())?;
    let state = Arc::new(AppState::new(config.clone(), store));
    tracing::info!("IrixDB listening on http://{}", bind);
    serve(bind, state).await
}

pub async fn run_dev(config: Config) -> anyhow::Result<()> {
    let bind = config.bind_addr("127.0.0.1:4123");
    let store = irix_db::Store::open(config.data_dir().as_path())?;
    let state = Arc::new(AppState::new(config.clone(), store));
    tracing::info!("IrixDB dev server on http://{}", bind);
    serve(bind, state).await
}

async fn serve(bind: String, state: Arc<AppState>) -> anyhow::Result<()> {
    let app = Router::new()
        .route("/health", axum::routing::get(routes::health_route))
        .nest("/auth", auth_routes::router())
        .merge(routes::protected_router())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = TcpListener::bind(&bind).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

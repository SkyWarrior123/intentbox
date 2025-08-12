use axum::{
    extract::{State, Json},
    http::StatusCode,
    routing::post,
    Router,
};
use serde::{Deserialize, Serialize};
use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

/// Application‑wide shared state.
#[derive(Clone, Default)]
struct AppState {
    intents: Arc<Mutex<Vec<Intent>>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Intent {
    id: String,
    user: String,
    sell_token: String,
    buy_token: String,
    sell_amount: String,
    min_buy_amount: String,
}

#[derive(Debug, Deserialize)]
struct CreateIntent {
    user: String,
    sell_token: String,
    buy_token: String,
    sell_amount: String,
    min_buy_amount: String,
}

#[tokio::main]
async fn main() {
    // ---- tracing / logging --------------------------------------------------
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "intentbox=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // ---- router -------------------------------------------------------------
    let state = AppState::default();
    let app = Router::new()
        .route("/intents", post(create_intent).get(list_intents))
        .with_state(state);

    // ---- start server (axum 0.7 idiom) -------------------------------------
    let listen_addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("🚀  Listening on http://{listen_addr}");
    let listener = TcpListener::bind(listen_addr).await.expect("bind failed");
    axum::serve(listener, app).await.expect("server error");
}

/// POST /intents
async fn create_intent(
    State(state): State<AppState>,
    Json(payload): Json<CreateIntent>,
) -> Result<(StatusCode, Json<Intent>), StatusCode> {
    let mut store = state
        .intents
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if payload.user.trim().is_empty()
        || payload.sell_token.trim().is_empty()
        || payload.buy_token.trim().is_empty()
    {
        return Err(StatusCode::BAD_REQUEST);
    }

    let intent = Intent {
        id: Uuid::new_v4().to_string(),
        user: payload.user,
        sell_token: payload.sell_token,
        buy_token: payload.buy_token,
        sell_amount: payload.sell_amount,
        min_buy_amount: payload.min_buy_amount,
    };

    store.push(intent.clone());
    Ok((StatusCode::CREATED, Json(intent)))
}

/// GET /intents
async fn list_intents(State(state): State<AppState>) -> Result<Json<Vec<Intent>>, StatusCode> {
    let store = state
        .intents
        .lock()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(store.clone()))
}

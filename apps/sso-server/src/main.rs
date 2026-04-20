use axum::{extract::Json, http::StatusCode, routing::{get, post}, Router};
use serde::{Deserialize, Serialize};
use tokio::net::TcpListener;
use tracing_subscriber;

const HARDCODED_TOKEN: &str = "gsdemo-static-token-2026";

#[derive(Serialize)]
struct LoginResponse {
    token: String,
}

#[derive(Deserialize)]
struct VerifyRequest {
    token: String,
}

#[derive(Serialize)]
struct VerifyResponse {
    valid: bool,
}

async fn health() -> &'static str {
    "ok"
}

async fn login() -> Json<LoginResponse> {
    Json(LoginResponse {
        token: HARDCODED_TOKEN.to_string(),
    })
}

async fn verify(Json(req): Json<VerifyRequest>) -> Json<VerifyResponse> {
    Json(VerifyResponse {
        valid: req.token == HARDCODED_TOKEN,
    })
}

#[tokio::main]
async fn main() {
    tracing_subscriber::init();

    let app = Router::new()
        .route("/health", get(health))
        .route("/login", post(login))
        .route("/verify", post(verify));

    let addr = std::env::var("SSO_ADDR").unwrap_or_else(|_| "0.0.0.0:3001".into());
    let listener = TcpListener::bind(&addr).await.unwrap();
    tracing::info!("sso-server listening on {addr}");
    axum::serve(listener, app).await.unwrap();
}

mod grpc;
mod state;
mod dto;
mod handlers;
mod errors;
mod config;

use crate::grpc::user::user_service_client::UserServiceClient;
use crate::handlers::users::{create_user_handler, get_user_by_login_handler};
use crate::state::AppState;
use axum::Router;
use axum::routing::{get, post};
use tokio::net::TcpListener;
use crate::config::Settings;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::load()?;

    let user_client =
        UserServiceClient::connect(settings.backend.url).await?;

    let state = AppState {
        user_client,
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/users", post(create_user_handler))
        .route("/users/by-login/{login}", get(get_user_by_login_handler))
        .with_state(state);

    let addr = format!("{}:{}", settings.server.host, settings.server.port);

    let listener = TcpListener::bind(&addr).await
        .expect("failed to bind TCP listener");

    println!("BFF listening on {}", addr);

    axum::serve(listener, app).await
        .expect("failed to start server");

    Ok(())
}

async fn health() -> &'static str {
    "OK"
}

mod grpc;
mod state;
mod dto;
mod handlers;
mod errors;
mod config;
mod auth;

use crate::auth::oidc::{build_oidc_client, OidcProvider};
use crate::config::Settings;
use crate::grpc::user::user_service_client::UserServiceClient;
use crate::handlers::auth::auth_router;
use crate::handlers::users::{create_user_handler, get_user_by_login_handler};
use crate::state::AppState;
use axum::routing::{get, post};
use axum::Router;
use openidconnect::reqwest;
use tokio::net::TcpListener;
use tower_sessions::cookie::SameSite;
use tower_sessions::{MemoryStore, SessionManagerLayer};
use crate::grpc::auth::authentication_service_client::AuthenticationServiceClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::load()?;

    let auth = settings.auth.keycloak;

    let oidc_http_client = reqwest::ClientBuilder::new()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;

    let oidc_client = build_oidc_client(
        &auth.issuer,
        &auth.client_id,
        &auth.client_secret,
        &auth.redirect_url,
    ).await?;
    
    let state = AppState {
        auth_client: AuthenticationServiceClient::connect(settings.backend.url.clone()).await?,
        user_client: UserServiceClient::connect(settings.backend.url.clone()).await?,
        oidc: OidcProvider {
            client: oidc_client,
            http_client: oidc_http_client,
        },
    };

    let session_store = MemoryStore::default();

    let session_layer = SessionManagerLayer::new(session_store)
        .with_http_only(true)
        .with_same_site(SameSite::Lax)
        .with_secure(false);

    let app = Router::new()
        .route("/health", get(health))
        .nest("/auth", auth_router())
        .route("/users", post(create_user_handler))
        .route("/users/by-login/{login}", get(get_user_by_login_handler))
        .layer(session_layer)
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

use crate::auth::error_codes::INVALID_AUTH_STATE;
use crate::auth::extractor::CurrentUser;
use crate::auth::model::AuthenticatedUser;
use crate::auth::session::{store_pending_authorization, take_pending_authorization};
use crate::errors::ApiError;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tower_sessions::Session;

const SESSION_AUTHENTICATED_USER: &str = "authenticated_user";

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login))
        .route("/callback", get(callback))
        .route("/me", get(me))
        .route("/logout", get(logout))
}

pub async fn login(
    State(state): State<AppState>,
    session: Session,
) -> Result<Redirect, ApiError> {
    let authorization = state.oidc.authorization_request();

    store_pending_authorization(
        &session,
        authorization.pending,
    ).await?;

    Ok(Redirect::temporary(authorization.url.as_str()))
}

#[derive(Debug, Deserialize)]
pub struct AuthCallback {
    pub code: String,
    pub state: String,
}

pub async fn callback(
    State(state): State<AppState>,
    session: Session,
    Query(params): Query<AuthCallback>
) -> Result<Redirect, ApiError> {
    let pending = take_pending_authorization(&session).await?;

    validate_state(&params.state, &pending.state)?;

    let identity = state.oidc
        .authenticate_callback(
            params.code,
            pending.pkce_verifier,
            pending.nonce,
        )
        .await?;

    let user = AuthenticatedUser {
        issuer: identity.issuer,
        subject: identity.subject,
        username: identity.username,
        email: identity.email,
    };

    session
        .insert(SESSION_AUTHENTICATED_USER, &user)
        .await?;

    Ok(Redirect::to("http://localhost:9001"))
}

async fn me(
    CurrentUser(user): CurrentUser,
) -> Result<Json<AuthenticatedUser>, ApiError> {
    Ok(Json(user))
}

async fn logout(
    session: Session,
) -> Result<StatusCode, ApiError> {
    session.flush().await?;

    Ok(StatusCode::NO_CONTENT)
}

fn validate_state(
    received: &str,
    expected: &str,
) -> Result<(), ApiError> {
    if received != expected {
        return Err(ApiError::unauthorized(
            INVALID_AUTH_STATE,
            "Invalid authentication state",
        ));
    }

    Ok(())
}

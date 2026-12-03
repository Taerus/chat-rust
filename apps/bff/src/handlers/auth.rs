use crate::auth::error_codes::INVALID_AUTH_STATE;
use crate::auth::extractor::CurrentUser;
use crate::auth::model::AuthenticatedUser;
use crate::auth::session::{store_authenticateid_user, store_pending_authorization, take_pending_authorization};
use crate::errors::ApiError;
use crate::state::AppState;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use tonic::Code;
use tonic_types::StatusExt;
use tower_sessions::Session;
use uuid::Uuid;
use crate::grpc::auth::ResolveUserRequest;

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
    session.flush().await?;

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

    let request = ResolveUserRequest {
        subject: identity.subject.clone(),
        issuer: identity.issuer.clone(),
    };

    let mut client = state.auth_client.clone();

    let response = match client.resolve_user(request).await {
        Ok(response) => response.into_inner(),
        Err(status) if is_identity_not_found(&status) => {
            return Err(ApiError::new(
                StatusCode::FORBIDDEN,
                "REGISTRATION_REQUIRED",
                "User registration is required"
            ))
        },
        Err(status) => return Err(status.into()),
    };

    let user_id = Uuid::parse_str(&response.user_id)
        .map_err(|_| ApiError::internal("Invalid user identifier returned by backend"))?;

    store_authenticateid_user(
        &session,
        AuthenticatedUser { user_id }
    ).await?;

    Ok(Redirect::to("http://localhost:9001"))
}

fn is_identity_not_found(status: &tonic::Status) -> bool {
    status.code() == Code::NotFound && status
        .get_details_error_info()
        .is_some_and(|info| {
            info.reason == "USER_IDENTITY_NOT_FOUND"
        })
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

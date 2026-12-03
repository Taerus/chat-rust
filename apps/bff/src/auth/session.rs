use crate::auth::error_codes::INVALID_AUTH_FLOW;
use crate::errors::ApiError;
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use crate::auth::model::AuthenticatedUser;

const SESSION_PENDING_AUTHORIZATION: &str = "pending_authorization";
pub const SESSION_AUTHENTICATED_USER: &str = "authenticated_user";

#[derive(Debug, Serialize, Deserialize)]
pub struct PendingAuthorization {
    pub state: String,
    pub nonce: String,
    pub pkce_verifier: String,
}

pub async fn store_pending_authorization(
    session: &Session,
    authorization: PendingAuthorization,
) -> Result<(), ApiError> {
    session
        .insert(SESSION_PENDING_AUTHORIZATION, authorization)
        .await?;

    Ok(())
}

pub async fn take_pending_authorization(
    session: &Session,
) -> Result<PendingAuthorization, ApiError> {
    session
        .remove(SESSION_PENDING_AUTHORIZATION)
        .await?
        .ok_or_else(|| ApiError::unauthorized(
            INVALID_AUTH_FLOW,
            "Authentication session is missing or expired",
        ))
}

pub async fn store_authenticateid_user(
    session: &Session,
    user: AuthenticatedUser,
) -> Result<(), ApiError> {
    session.cycle_id().await?;
    session.insert(SESSION_AUTHENTICATED_USER, user).await?;

    Ok(())
}

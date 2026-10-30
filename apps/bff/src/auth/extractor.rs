use crate::auth::error_codes::UNAUTHENTICATED;
use crate::auth::model::AuthenticatedUser;
use crate::auth::session;
use crate::errors::ApiError;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use tower_sessions::Session;

#[derive(Debug, Clone)]
pub struct CurrentUser(pub AuthenticatedUser);

impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &S
    ) -> Result<Self, Self::Rejection> {
        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|_| ApiError::internal("Unable to access session"))?;

        let user = session
            .get::<AuthenticatedUser>(session::SESSION_AUTHENTICATED_USER)
            .await?
            .ok_or_else(|| ApiError::unauthorized(
                UNAUTHENTICATED,
                "Authentication required",
            ))?;

        Ok(Self(user))
    }
}
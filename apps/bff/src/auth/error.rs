use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("OIDC provider is misconfigured")]
    ProviderConfiguration,

    #[error("OIDC token exchange failed")]
    TokenExchange,

    #[error("OIDC response does not contain an ID token")]
    MissingIdToken,

    #[error("OIDC ID token validation failed")]
    InvalidIdToken,
}
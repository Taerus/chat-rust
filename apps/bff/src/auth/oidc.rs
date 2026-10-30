use crate::auth::error::AuthError;
use crate::auth::model::OidcIdentity;
use crate::auth::session::PendingAuthorization;
use openidconnect::core::{CoreAuthenticationFlow, CoreClient, CoreIdTokenClaims, CoreProviderMetadata};
use openidconnect::reqwest::redirect::Policy;
use openidconnect::reqwest::{ClientBuilder, Url};
use openidconnect::TokenResponse;
use openidconnect::{AuthorizationCode, ClientId, ClientSecret, CsrfToken, EndpointMaybeSet, EndpointNotSet, EndpointSet, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, reqwest};

pub struct AuthorizationRequest {
    pub url: Url,
    pub pending: PendingAuthorization,
}

pub type OidcClient = CoreClient<
    EndpointSet,      // authorization
    EndpointNotSet,   // device authorization
    EndpointNotSet,   // introspection
    EndpointNotSet,   // revocation
    EndpointMaybeSet, // token
    EndpointMaybeSet, // userinfo
>;

#[derive(Clone)]
pub struct OidcProvider {
    pub client: OidcClient,
    pub http_client: reqwest::Client,
}

impl OidcProvider {
    pub fn authorization_request(&self) -> AuthorizationRequest {
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let (url, csrf_token, nonce) = self.client
            .authorize_url(
                CoreAuthenticationFlow::AuthorizationCode,
                CsrfToken::new_random,
                Nonce::new_random,
            )
            .add_scope(Scope::new("openid".into()))
            .add_scope(Scope::new("profile".into()))
            .add_scope(Scope::new("email".into()))
            .set_pkce_challenge(pkce_challenge)
            .url();

        AuthorizationRequest {
            url,
            pending: PendingAuthorization {
                state: csrf_token.secret().to_owned(),
                nonce: nonce.secret().to_owned(),
                pkce_verifier: pkce_verifier.secret().to_owned(),
            },
        }
    }

    pub async fn authenticate_callback(
        &self,
        code: String,
        pkce_verifier: String,
        nonce: String,
    ) -> Result<OidcIdentity, AuthError> {
        let token_response = self.client
            .exchange_code(AuthorizationCode::new(code))
            .map_err(|_| AuthError::ProviderConfiguration)?
            .set_pkce_verifier(PkceCodeVerifier::new(pkce_verifier))
            .request_async(&self.http_client)
            .await
            .map_err(|_| AuthError::TokenExchange)?;

        let id_token = token_response
            .id_token()
            .ok_or(AuthError::MissingIdToken)?;

        let nonce = Nonce::new(nonce);

        let claims: &CoreIdTokenClaims = id_token
            .claims(
                &self.client.id_token_verifier(),
                &nonce,
            )
            .map_err(|_| AuthError::InvalidIdToken)?;

        Ok(OidcIdentity {
            issuer: claims.issuer().to_string(),
            subject: claims.subject().to_string(),
            username: claims.preferred_username().map(|value| value.as_str().to_owned()),
            email: claims.email().map(|value| value.as_str().to_owned()),
        })
    }
}

pub async fn build_oidc_client(
    issuer: &str,
    client_id: &str,
    client_secret: &str,
    redirect_url: &str,
) -> Result<OidcClient, Box<dyn std::error::Error>> {
    let http_client = ClientBuilder::new()
        .redirect(Policy::none())
        .build()?;

    let provider_metadata = CoreProviderMetadata::discover_async(
        IssuerUrl::new(issuer.to_owned())?,
        &http_client,
    )
    .await?;

    let client = CoreClient::from_provider_metadata(
        provider_metadata,
        ClientId::new(client_id.to_owned()),
        Some(ClientSecret::new(client_secret.to_owned())),
    )
    .set_redirect_uri(
        RedirectUrl::new(redirect_url.to_owned())?
    );

    Ok(client)
}
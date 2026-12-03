use crate::auth::oidc::OidcProvider;
use crate::grpc::user::user_service_client::UserServiceClient;
use tonic::transport::Channel;
use crate::grpc::auth::authentication_service_client::AuthenticationServiceClient;

#[derive(Clone)]
pub struct AppState {
    pub auth_client: AuthenticationServiceClient<Channel>,
    pub user_client: UserServiceClient<Channel>,
    pub oidc: OidcProvider
}
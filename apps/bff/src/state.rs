use crate::auth::oidc::OidcProvider;
use crate::grpc::user::user_service_client::UserServiceClient;
use tonic::transport::Channel;

#[derive(Clone)]
pub struct AppState {
    pub user_client: UserServiceClient<Channel>,
    pub oidc: OidcProvider
}
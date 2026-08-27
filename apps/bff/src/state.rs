use tonic::transport::Channel;
use crate::grpc::user::user_service_client::UserServiceClient;

#[derive(Clone)]
pub struct AppState {
    pub user_client: UserServiceClient<Channel>,
}
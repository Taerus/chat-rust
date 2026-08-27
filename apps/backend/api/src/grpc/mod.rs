pub mod user_service;
mod errors;

pub mod user {
    tonic::include_proto!("chat.user.v1");
}
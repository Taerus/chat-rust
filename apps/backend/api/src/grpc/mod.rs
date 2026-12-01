pub mod user_service;
pub mod auth_service;
mod errors;

pub mod user {
    tonic::include_proto!("chat.user.v1");
}

pub mod auth {
    tonic::include_proto!("chat.auth.v1");
}
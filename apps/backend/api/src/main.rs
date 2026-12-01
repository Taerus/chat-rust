mod config;
mod grpc;

use crate::config::Settings;
use crate::grpc::user::user_service_server::UserServiceServer;
use crate::grpc::user_service::UserGrpcService;
use application::users::{CreateUserUseCase, GetUserByLoginUseCase};
use infrastructure::postgres::users::repository::PgUserRepository;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use application::identity::use_cases::resolve_user::ResolveUserUseCase;
use infrastructure::postgres::auth::repository::PgUserIdentityRepository;
use crate::grpc::auth::authentication_service_server::AuthenticationServiceServer;
use crate::grpc::auth_service::AuthGrpcService;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::load().expect("Failed to load configuration");

    let pool = PgPoolOptions::new()
        .max_connections(settings.database.max_connections)
        .connect(&settings.database.url)
        .await?;

    let user_repository = Arc::new(PgUserRepository::new(pool.clone()));

    let create_user_use_case =
        Arc::new(CreateUserUseCase::new(user_repository.clone()));

    let get_user_by_login_case =
        Arc::new(GetUserByLoginUseCase::new(user_repository.clone()));

    let user_service = UserGrpcService::new(
        create_user_use_case,
        get_user_by_login_case,
    );


    let identity_repository = Arc::new(PgUserIdentityRepository::new(pool));

    let resolve_user_use_case =
        Arc::new(ResolveUserUseCase::new(identity_repository.clone()));

    let authentication_service = AuthGrpcService::new(
        resolve_user_use_case,
    );


    let addr = format!("{}:{}", settings.server.host, settings.server.port).parse()?;

    println!("gRPC server started on {}", addr);

    tonic::transport::Server::builder()
        .add_service(UserServiceServer::new(user_service))
        .add_service(AuthenticationServiceServer::new(authentication_service))
        .serve(addr)
        .await?;

    Ok(())
}
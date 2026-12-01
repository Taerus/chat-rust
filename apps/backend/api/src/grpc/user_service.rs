use super::errors::grpc_error;
use super::user::user_service_server::UserService;
use super::user::{CreateUserRequest, CreateUserResponse, GetUserByLoginRequest, GetUserByLoginResponse};
use application::users::{CreateUserCommand, CreateUserUseCase, GetUserByLoginQuery, GetUserByLoginUseCase, UserApplicationError};
use domain::users::UserDomainError;
use std::error::Error;
use std::sync::Arc;
use tonic::{Code, Request, Response, Status};

pub struct UserGrpcService {
    create_user: Arc<CreateUserUseCase>,
    get_user_by_login: Arc<GetUserByLoginUseCase>,
}

impl UserGrpcService {
    pub fn new(
        create_user: Arc<CreateUserUseCase>,
        get_user_by_login: Arc<GetUserByLoginUseCase>,
    ) -> Self {
        Self {
            create_user,
            get_user_by_login,
        }
    }
}

#[tonic::async_trait]
impl UserService for UserGrpcService {
    async fn create_user(&self, request: Request<CreateUserRequest>) -> Result<Response<CreateUserResponse>, Status> {
        let request = request.into_inner();

        let command = CreateUserCommand {
            login: request.login,
            display_name: request.display_name,
        };

        let result = self.create_user
            .execute(command).await
            .map_err(map_user_application_error)?;

        Ok(Response::new(CreateUserResponse {
            id: result.id.to_string(),
            login: result.login,
            display_name: result.display_name,
        }))
    }

    async fn get_user_by_login(&self, request: Request<GetUserByLoginRequest>) -> Result<Response<GetUserByLoginResponse>, Status> {
        let request = request.into_inner();

        let query = GetUserByLoginQuery {
            login: request.login,
        };

        let result = self.get_user_by_login
            .execute(query).await
            .map_err(map_user_application_error)?;

        Ok(Response::new(GetUserByLoginResponse {
            id: result.id.to_string(),
            login: result.login,
            display_name: result.display_name,
        }))
    }
}

fn map_user_application_error(err: UserApplicationError) -> Status {
    match err {
        UserApplicationError::Domain(domain_err) => {
            map_user_domain_error(domain_err)
        }

        UserApplicationError::LoginAlreadyExists => grpc_error(
            Code::AlreadyExists,
            "USER_ALREADY_EXISTS",
            "user",
            err.to_string(),
        ),

        UserApplicationError::NotFound => grpc_error(
            Code::NotFound,
            "USER_NOT_FOUND",
            "user",
            err.to_string(),
        ),

        UserApplicationError::Repository(err) => {
            let err = err.source().expect("source error missing");
            eprintln!("[CRITICAL] Repository error: {err}");
            tonic::Status::internal("An unexpected error occurred")
        }
    }
}

fn map_user_domain_error(err: UserDomainError) -> Status {
    match err {
        UserDomainError::EmptyLogin => grpc_error(
            Code::InvalidArgument,
            "INVALID_LOGIN",
            "user",
            "login cannot be empty",
        ),

        UserDomainError::LoginTooLong => grpc_error(
            Code::InvalidArgument,
            "INVALID_LOGIN",
            "user",
            "login cannot exceed 20 characters",
        ),

        UserDomainError::InvalidLogin => grpc_error(
            Code::InvalidArgument,
            "INVALID_LOGIN",
            "user",
            "login format is invalid",
        ),

        UserDomainError::EmptyDisplayName => grpc_error(
            Code::InvalidArgument,
            "INVALID_DISPLAY_NAME",
            "user",
            "display name cannot be empty",
        ),
    }
}
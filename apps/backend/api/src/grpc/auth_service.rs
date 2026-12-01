use std::error::Error;
use crate::grpc::auth::authentication_service_server::AuthenticationService;
use crate::grpc::auth::{ResolveUserRequest, ResolveUserResponse};
use crate::grpc::errors::grpc_error;
use application::identity::errors::UserIdentityApplicationError;
use application::identity::use_cases::resolve_user::{ResolveUserQuery, ResolveUserUseCase};
use std::sync::Arc;
use tonic::{Code, Request, Response, Status};

pub struct AuthGrpcService {
    resolve_user: Arc<ResolveUserUseCase>
}

impl AuthGrpcService {
    pub fn new(resolve_user: Arc<ResolveUserUseCase>) -> Self {
        Self { resolve_user }
    }
}

#[tonic::async_trait]
impl AuthenticationService for AuthGrpcService {
    async fn resolve_user(&self, request: Request<ResolveUserRequest>) -> Result<Response<ResolveUserResponse>, Status> {
        let request = request.into_inner();

        let query = ResolveUserQuery {
            issuer: request.issuer,
            subject: request.subject,
        };

        let result = self.resolve_user
            .execute(query).await
            .map_err(map_user_identity_application_error)?;

        Ok(Response::new(ResolveUserResponse {
            user_id: result.user_id.to_string(),
        }))
    }
}

fn map_user_identity_application_error(err: UserIdentityApplicationError) -> tonic::Status {
    match err {
        UserIdentityApplicationError::AlreadyExists => grpc_error(
            Code::AlreadyExists,
            "USER_IDENTITY_ALREADY_EXISTS",
            "identity",
            err.to_string(),
        ),

        UserIdentityApplicationError::NotFound => grpc_error(
            Code::NotFound,
            "USER_IDENTITY_NOT_FOUND",
            "identity",
            err.to_string(),
        ),

        UserIdentityApplicationError::Repository(err) => {
            let err = err.source().expect("source error missing");
            eprintln!("[CRITICAL] Infrastructure error: {err}");
            tonic::Status::internal("An unexpected error occurred")
        }
    }
}
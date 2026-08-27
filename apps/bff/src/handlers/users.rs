use crate::dto::users::{CreateUserRequestDto, UserResponseDto};
use crate::errors::ApiError;
use crate::grpc::user::{CreateUserRequest, GetUserByLoginRequest};
use crate::state::AppState;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

pub async fn create_user_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreateUserRequestDto>
) -> Result<(StatusCode, Json<UserResponseDto>), ApiError> {
    let mut client = state.user_client.clone();

    let request = CreateUserRequest::from(payload);

    let response = client
        .create_user(request).await?
        .into_inner();

    Ok((StatusCode::CREATED, Json(response.into())))
}

pub async fn get_user_by_login_handler(
    State(state): State<AppState>,
    Path(login): Path<String>,
) -> Result<(StatusCode, Json<UserResponseDto>), ApiError> {
    let mut client = state.user_client.clone();

    let request = GetUserByLoginRequest { login };

    let response = client
        .get_user_by_login(request).await?
        .into_inner();

    Ok((StatusCode::OK, Json(response.into())))
}

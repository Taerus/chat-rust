use crate::grpc::user::{CreateUserRequest, CreateUserResponse, GetUserByLoginResponse};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct CreateUserRequestDto {
    pub login: String,
    pub display_name: String,
}

impl From<CreateUserRequestDto> for CreateUserRequest {
    fn from(dto: CreateUserRequestDto) -> Self {
        Self {
            login: dto.login,
            display_name: dto.display_name,
        }
    }
}


#[derive(Debug, Serialize)]
pub struct UserResponseDto {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

impl From<CreateUserResponse> for UserResponseDto {
    fn from(res: CreateUserResponse) -> Self {
        Self {
            id: res.id,
            login: res.login,
            display_name: res.display_name,
        }
    }
}

impl From<GetUserByLoginResponse> for UserResponseDto {
    fn from(res: GetUserByLoginResponse) -> Self {
        Self {
            id: res.id,
            login: res.login,
            display_name: res.display_name,
        }
    }
}

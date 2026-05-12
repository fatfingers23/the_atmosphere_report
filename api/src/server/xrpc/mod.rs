use axum::{
    Json,
    response::{IntoResponse, Response},
};
use reqwest::StatusCode;

pub mod dad_pds_feed;

pub struct XrpcErrorResponse {
    error: XrpcError,
    pub status: StatusCode,
}

impl XrpcErrorResponse {
    pub fn internal_server_error() -> Self {
        Self {
            error: XrpcError {
                error: "InternalServerError".to_string(),
                message: None,
            },
            status: StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn auth_missing() -> Self {
        Self {
            error: XrpcError {
                error: "AuthMissing".to_string(),
                message: Some("Authentication Required".to_string()),
            },
            status: StatusCode::UNAUTHORIZED,
        }
    }

    pub fn _invalid_token(_message: Option<&str>) -> Self {
        Self {
            error: XrpcError {
                error: "InvalidToken".to_string(),
                message: None,
            },
            status: StatusCode::UNAUTHORIZED,
        }
    }
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct XrpcError {
    pub error: String,
    #[serde(skip_serializing_if = "std::option::Option::is_none")]
    pub message: Option<String>,
}

impl IntoResponse for XrpcErrorResponse {
    fn into_response(self) -> Response {
        (self.status, Json(self.error)).into_response()
    }
}

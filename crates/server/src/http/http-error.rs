use axum::Json;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use markhor_contract::ids::EnvironmentId;
use markhor_contract::reply::{ErrorCode, ErrorReply};

use crate::op_error::OpError;

#[derive(Debug)]
pub struct ApiError {
    pub environment_id: Option<EnvironmentId>,
    pub code: ErrorCode,
    pub message: String,
    pub detail: Option<String>,
    pub retry_after_secs: Option<u64>,
    pub reset_at: Option<String>,
    status: Option<StatusCode>,
}

impl ApiError {
    pub fn new(
        environment_id: Option<EnvironmentId>,
        code: ErrorCode,
        message: impl Into<String>,
    ) -> Self {
        Self {
            environment_id,
            code,
            message: message.into(),
            detail: None,
            retry_after_secs: None,
            reset_at: None,
            status: None,
        }
    }

    pub fn persistence(environment_id: EnvironmentId, message: impl Into<String>) -> Self {
        Self::new(Some(environment_id), ErrorCode::PersistenceFailed, message)
    }

    pub fn rate_limited(
        environment_id: EnvironmentId,
        message: impl Into<String>,
        retry_after_secs: u64,
    ) -> Self {
        Self {
            retry_after_secs: Some(retry_after_secs),
            ..Self::new(Some(environment_id), ErrorCode::RateLimited, message)
        }
    }

    pub fn invalid(environment_id: EnvironmentId, message: impl Into<String>) -> Self {
        Self::new(Some(environment_id), ErrorCode::Invalid, message)
    }

    pub fn from_op(environment_id: EnvironmentId, error: OpError) -> Self {
        match error {
            OpError::Rejected {
                code,
                message,
                detail,
            } => Self {
                detail,
                ..Self::new(Some(environment_id), code, message)
            },
            OpError::Persistence(detail) => {
                tracing::error!(%detail, "persistence failed; outcome unknown to client");

                Self::new(
                    Some(environment_id),
                    ErrorCode::PersistenceFailed,
                    "not confirmed; retry with the same id",
                )
            }
        }
    }

    pub fn with_status(mut self, status: StatusCode) -> Self {
        self.status = Some(status);

        self
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status.unwrap_or_else(|| {
            StatusCode::from_u16(self.code.http_status())
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
        });
        let body = ErrorReply {
            environment_id: self.environment_id,
            error: self.code,
            message: self.message,
            detail: self.detail,
            reset_at: self.reset_at,
        };
        let mut response = (status, Json(body)).into_response();

        if let Some(seconds) = self.retry_after_secs {
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
        }

        response
    }
}

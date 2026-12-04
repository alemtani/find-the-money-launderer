//! Error responses: a status and an [`ApiError`] body. The body is boxed: it can carry a whole
//! game view (`412`), and errors travel through `Result`s on every request.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use game::GameId;

use crate::api::{ApiError, ErrorCode};
use crate::db::DbError;

#[derive(Debug, Clone, PartialEq)]
pub struct ApiErrorResponse(pub StatusCode, pub Box<ApiError>);

impl ApiErrorResponse {
    pub fn new(status: StatusCode, code: ErrorCode, message: impl Into<String>) -> Self {
        ApiErrorResponse(
            status,
            Box::new(ApiError {
                code,
                message: message.into(),
                game_id: None,
                current_view: None,
            }),
        )
    }

    /// `401`: a missing, malformed or unknown player token.
    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            ErrorCode::Unauthorized,
            "a valid player token is required",
        )
    }

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, ErrorCode::NotFound, "not found")
    }

    /// `409`: the player already has `game_id` on this scenario.
    pub fn game_exists(game_id: GameId) -> Self {
        let mut error = Self::new(
            StatusCode::CONFLICT,
            ErrorCode::GameExists,
            "you already have a game on this case",
        );
        error.1.game_id = Some(game_id);
        error
    }

    /// `500`, with no details for the client. The cause goes to the server's log.
    pub fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            ErrorCode::Internal,
            "internal error",
        )
    }
}

impl IntoResponse for ApiErrorResponse {
    fn into_response(self) -> Response {
        (self.0, Json(*self.1)).into_response()
    }
}

impl From<DbError> for ApiErrorResponse {
    fn from(error: DbError) -> Self {
        eprintln!("database error: {error}");
        ApiErrorResponse::internal()
    }
}

impl From<rusqlite::Error> for ApiErrorResponse {
    fn from(error: rusqlite::Error) -> Self {
        DbError::from(error).into()
    }
}

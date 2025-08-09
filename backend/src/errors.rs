use axum::{
    Json,
    response::{IntoResponse, Response},
};
use reqwest::StatusCode;

#[derive(Debug)]
pub enum Error {
    InternalServerError(String),
    EnvError,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Error::InternalServerError(msg) => {
                let body = Json(format!("Internal Server Error: {}", msg));
                (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
            }
            Error::EnvError => {
                let body = Json("Failed to source environment variables");
                (StatusCode::INTERNAL_SERVER_ERROR, body).into_response()
            }
        }
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Error::InternalServerError(s.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait ResultDiscardExt<T, F, E> {
    fn disc(self, new_err: E) -> Result<T>;
}

impl<T, F, E> ResultDiscardExt<T, F, E> for std::result::Result<T, F>
where
    E: Into<Error>,
{
    fn disc(self, new_err: E) -> Result<T> {
        self.map_err(|_| new_err.into())
    }
}

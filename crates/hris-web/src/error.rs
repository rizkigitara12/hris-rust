//! Error aplikasi dan render halaman error monokrom.

use crate::i18n::{I18n, Lang};
use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use hris_db::DbError;

#[derive(Debug)]
pub enum AppError {
    Forbidden,
    NotFound,
    Db(DbError),
    Askama(String),
}

impl From<DbError> for AppError {
    fn from(error: DbError) -> Self {
        match error {
            DbError::NotFound => Self::NotFound,
            other => Self::Db(other),
        }
    }
}

impl From<askama::Error> for AppError {
    fn from(error: askama::Error) -> Self {
        Self::Askama(error.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, title_key, body_key) = match &self {
            Self::Forbidden => (StatusCode::FORBIDDEN, "err.403_title", "err.403_body"),
            Self::NotFound => (StatusCode::NOT_FOUND, "err.404_title", "err.404_body"),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "err.500_title",
                "err.500_body",
            ),
        };
        match &self {
            Self::Forbidden | Self::NotFound => {}
            Self::Db(error) => tracing::error!(error = %error, "kesalahan database"),
            Self::Askama(error) => tracing::error!(error = %error, "render template gagal"),
        }
        let i18n = I18n::new(Lang::Id);
        let template = ErrorTemplate {
            i18n,
            status: status.as_u16(),
            title: i18n.t(title_key).to_string(),
            body: i18n.t(body_key).to_string(),
        };
        match template.render() {
            Ok(html) => (status, Html(html)).into_response(),
            Err(_) => (status, "Terjadi kesalahan").into_response(),
        }
    }
}

#[derive(askama::Template)]
#[template(path = "error.html")]
struct ErrorTemplate {
    i18n: I18n,
    status: u16,
    title: String,
    body: String,
}

pub type AppResult<T> = Result<T, AppError>;

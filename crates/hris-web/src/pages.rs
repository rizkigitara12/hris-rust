//! Route publik: health check dan pergantian bahasa.

use crate::auth::{LANG_COOKIE, NextParam, cookie_value, remember_language};
use crate::i18n::Lang;
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Json, Router};
use axum_extra::extract::CookieJar;
use serde_json::json;

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/lang/{lang}", get(set_lang))
        .route("/", get(root))
        .route("/favicon.ico", get(favicon))
}

async fn health(State(state): State<AppState>) -> Response {
    match state.db.health().await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({
                "status": "ok",
                "service": "hris-web",
                "version": env!("CARGO_PKG_VERSION"),
                "database": "ok"
            })),
        )
            .into_response(),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "status": "degraded",
                "service": "hris-web",
                "database": "error"
            })),
        )
            .into_response(),
    }
}

async fn root() -> Redirect {
    Redirect::to("/dashboard")
}

async fn favicon() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn set_lang(
    Path(lang): Path<String>,
    Query(query): Query<NextParam>,
    headers: axum::http::HeaderMap,
    jar: CookieJar,
) -> Response {
    let parsed = Lang::parse(&lang);
    let next = if query.next.starts_with('/') && !query.next.starts_with("//") {
        query.next.as_str()
    } else {
        "/dashboard"
    };
    let _ = headers;
    let jar = remember_language(jar, parsed);
    (jar, Redirect::to(next)).into_response()
}

#[allow(dead_code)]
fn current_lang(headers: &axum::http::HeaderMap) -> Lang {
    let header = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    cookie_value(header, LANG_COOKIE)
        .map(Lang::parse)
        .unwrap_or(Lang::Id)
}

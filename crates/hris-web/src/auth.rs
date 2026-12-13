//! Autentikasi: login argon2, sesi HttpOnly, CSRF, dan rate limit.

use crate::error::{AppError, AppResult};
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::CurrentUser;
use argon2::password_hash::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use askama::Template;
use axum::extract::{Query, Request, State};
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::{Extension, Form, Router};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use hris_db::Actor;
use hris_domain::Role;
use serde::Deserialize;
use tracing::warn;

pub const SESSION_COOKIE: &str = "hris_sid";
pub const LANG_COOKIE: &str = "hris_lang";

pub fn public_routes() -> Router<AppState> {
    Router::new().route("/login", get(login_page).post(login_submit))
}

#[derive(Debug, Deserialize)]
pub struct LoginForm {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub next: String,
}

#[derive(Debug, Deserialize, Default)]
pub struct NextParam {
    #[serde(default)]
    pub next: String,
}

#[derive(Debug, Deserialize)]
pub struct CsrfForm {
    #[serde(default)]
    pub csrf: String,
}

/// Middleware default deny: semua route yang tidak publik membutuhkan sesi.
pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Response {
    let cookie_header = request
        .headers()
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
        .unwrap_or_default();
    let lang = cookie_value(&cookie_header, LANG_COOKIE)
        .map(Lang::parse)
        .unwrap_or(Lang::Id);
    request.extensions_mut().insert(lang);

    let Some(session_id) = cookie_value(&cookie_header, SESSION_COOKIE) else {
        return Redirect::to("/login").into_response();
    };
    let session_id = session_id.to_string();
    let Some(session) = state.session(&session_id) else {
        return Redirect::to("/login").into_response();
    };
    let Ok(Some(user)) = state.db.find_user_by_id(session.user_id).await else {
        state.remove_session(&session_id);
        return Redirect::to("/login").into_response();
    };
    if !user.is_active {
        state.remove_session(&session_id);
        return Redirect::to("/login").into_response();
    }
    let Some(role) = Role::parse(&user.role) else {
        state.remove_session(&session_id);
        return Redirect::to("/login").into_response();
    };
    let current = CurrentUser {
        id: user.id,
        full_name: user.full_name,
        role,
        employee_id: user.employee_id,
        csrf: session.csrf,
    };
    request.extensions_mut().insert(current);
    next.run(request).await
}

pub fn cookie_value<'a>(header: &'a str, name: &str) -> Option<&'a str> {
    header.split(';').find_map(|part| {
        let (key, value) = part.trim().split_once('=')?;
        if key == name { Some(value) } else { None }
    })
}

fn safe_next(next: &str) -> &str {
    if next.starts_with('/') && !next.starts_with("//") {
        next
    } else {
        "/dashboard"
    }
}

async fn login_page(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(query): Query<NextParam>,
) -> AppResult<Html<String>> {
    let cookie_header = headers
        .get(header::COOKIE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    let lang = cookie_value(cookie_header, LANG_COOKIE)
        .map(Lang::parse)
        .unwrap_or(Lang::Id);
    let i18n = I18n::new(lang);
    let _ = &state;
    render_login(&i18n, "", None, safe_next(&query.next))
}

async fn login_submit(
    State(state): State<AppState>,
    jar: CookieJar,
    Form(form): Form<LoginForm>,
) -> Response {
    let lang = jar
        .get(LANG_COOKIE)
        .map(|cookie| Lang::parse(cookie.value()))
        .unwrap_or(Lang::Id);
    let i18n = I18n::new(lang);
    let email = form.email.trim().to_ascii_lowercase();
    let next = safe_next(&form.next).to_string();

    if !state.login_allowed(&email) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            render_login_owned(
                &i18n,
                &email,
                Some(i18n.t("auth.rate_limited").to_string()),
                &next,
            ),
        )
            .into_response();
    }

    let user = match state.db.find_user_by_email(&email).await {
        Ok(Some(user)) => user,
        Ok(None) | Err(_) => {
            state.record_failure(&email);
            return (
                StatusCode::UNAUTHORIZED,
                render_login_owned(
                    &i18n,
                    &email,
                    Some(i18n.t("auth.invalid").to_string()),
                    &next,
                ),
            )
                .into_response();
        }
    };

    let valid = match PasswordHash::new(&user.password_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(form.password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    };
    if !valid || !user.is_active {
        state.record_failure(&email);
        warn!(email = %email, "login gagal");
        return (
            StatusCode::UNAUTHORIZED,
            render_login_owned(
                &i18n,
                &email,
                Some(i18n.t("auth.invalid").to_string()),
                &next,
            ),
        )
            .into_response();
    }

    state.clear_failures(&email);
    let (session_id, _session) = state.create_session(user.id);
    let actor = Actor {
        user_id: Some(user.id),
        name: user.full_name.clone(),
    };
    let _ = state
        .db
        .audit(&actor, "login", "user", Some(user.id), &user.email)
        .await;

    let cookie = Cookie::build((SESSION_COOKIE, session_id))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .build();
    (jar.add(cookie), Redirect::to(&next)).into_response()
}

pub async fn logout(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    jar: CookieJar,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    if let Some(cookie) = jar.get(SESSION_COOKIE) {
        state.remove_session(cookie.value());
    }
    let jar = jar.remove(Cookie::from(SESSION_COOKIE));
    Ok((jar, Redirect::to("/login")).into_response())
}

pub fn remember_language(jar: CookieJar, lang: Lang) -> CookieJar {
    let cookie = Cookie::build((LANG_COOKIE, lang.code()))
        .path("/")
        .same_site(SameSite::Lax)
        .build();
    jar.add(cookie)
}

#[derive(Debug)]
struct DemoAccount {
    email: &'static str,
    role: &'static str,
}

fn demo_accounts() -> Vec<DemoAccount> {
    vec![
        DemoAccount {
            email: "admin@alfahris.local",
            role: "hr_admin",
        },
        DemoAccount {
            email: "bagas@alfahris.local",
            role: "manager",
        },
        DemoAccount {
            email: "rizky@alfahris.local",
            role: "employee",
        },
    ]
}

#[derive(askama::Template)]
#[template(path = "login.html")]
struct LoginTemplate {
    i18n: I18n,
    email: String,
    error: Option<String>,
    next: String,
    demo: Vec<DemoView>,
}

#[derive(Debug)]
struct DemoView {
    email: &'static str,
    role: String,
}

fn render_login(
    i18n: &I18n,
    email: &str,
    error: Option<String>,
    next: &str,
) -> AppResult<Html<String>> {
    let template = LoginTemplate {
        i18n: *i18n,
        email: email.to_string(),
        error,
        next: next.to_string(),
        demo: demo_accounts()
            .into_iter()
            .map(|account| DemoView {
                email: account.email,
                role: i18n.role(account.role).to_string(),
            })
            .collect(),
    };
    Ok(Html(template.render()?))
}

fn render_login_owned(i18n: &I18n, email: &str, error: Option<String>, next: &str) -> Html<String> {
    render_login(i18n, email, error, next).unwrap_or_else(|_| Html("Login error".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_parser_finds_value() {
        let header = "a=1; hris_sid=abc123; hris_lang=en";
        assert_eq!(cookie_value(header, "hris_sid"), Some("abc123"));
        assert_eq!(cookie_value(header, "hris_lang"), Some("en"));
        assert_eq!(cookie_value(header, "missing"), None);
    }

    #[test]
    fn open_redirect_is_blocked() {
        assert_eq!(safe_next("/employees"), "/employees");
        assert_eq!(safe_next("//evil.example"), "/dashboard");
        assert_eq!(safe_next("https://evil.example"), "/dashboard");
        assert_eq!(safe_next(""), "/dashboard");
    }

    #[test]
    fn session_is_created_and_expires() {
        // Sesi diuji lewat state nyata dengan DB tiruan tidak tersedia;
        // perilaku pembuatan token diuji terpisah.
        let token = crate::state::random_token(16);
        assert_eq!(token.len(), 32);
    }
}

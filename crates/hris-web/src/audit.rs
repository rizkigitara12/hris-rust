//! Audit viewer (HR only).

use crate::error::{AppError, AppResult};
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, CurrentUser, FlashQuery};
use askama::Template;
use axum::Extension;
use axum::extract::{Query, State};
use axum::response::Html;
use hris_db::AuditRow;

#[derive(Debug, Default, serde::Deserialize)]
pub struct AuditQuery {
    #[serde(flatten)]
    pub flash: FlashQuery,
}

pub async fn index(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(query): Query<AuditQuery>,
) -> AppResult<Html<String>> {
    if !user.role.can_view_audit() {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, "audit", "/audit");
    let logs = state.db.recent_audit(100).await?;
    let template = AuditTemplate {
        i18n,
        chrome,
        logs,
        flash: query.flash.resolve(&i18n),
    };
    Ok(Html(template.render()?))
}

#[derive(askama::Template)]
#[template(path = "audit.html")]
struct AuditTemplate {
    i18n: I18n,
    chrome: Chrome,
    logs: Vec<AuditRow>,
    flash: Option<crate::view::Flash>,
}

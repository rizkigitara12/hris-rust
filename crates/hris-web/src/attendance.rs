//! Modul kehadiran: absen masuk/pulang dan rekap bulan berjalan.

use crate::auth::CsrfForm;
use crate::error::{AppError, AppResult};
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, CurrentUser, Flash, FlashQuery, month_prefix, now_hhmm, today_iso};
use askama::Template;
use axum::extract::{Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Extension, Form};
use hris_db::{Actor, AttendanceRow, AttendanceSummary};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct AttendanceQuery {
    #[serde(flatten)]
    pub flash: FlashQuery,
}

pub async fn index(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(query): Query<AttendanceQuery>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, "attendance", "/attendance");
    let today = today_iso();
    let Some(employee_id) = user.employee_id else {
        return Err(AppError::Forbidden);
    };
    let month = month_prefix();
    let record = state.db.attendance_for(employee_id, &today).await?;
    let history = state.db.attendance_history(employee_id, &month).await?;
    let summary = state.db.attendance_summary(employee_id, &month).await?;
    let template = AttendanceTemplate {
        i18n,
        chrome,
        today_label: i18n.date_long(&today),
        record,
        history,
        summary,
        month_label: i18n.month_label(&month),
        flash: query.flash.resolve(&i18n),
    };
    Ok(Html(template.render()?))
}

pub async fn clock_in(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let employee_id = user.employee_id.ok_or(AppError::Forbidden)?;
    let today = today_iso();
    let time = now_hhmm();
    let late = hris_domain::late_minutes("08:00", &time) > 0;
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    let created = state
        .db
        .clock_in(employee_id, &today, &time, late, &actor)
        .await?;
    if created {
        Ok(Redirect::to("/attendance?ok=clock_in_ok").into_response())
    } else {
        Ok(Redirect::to("/attendance?err=already_in").into_response())
    }
}

pub async fn clock_out(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let employee_id = user.employee_id.ok_or(AppError::Forbidden)?;
    let today = today_iso();
    if let Some(record) = state.db.attendance_for(employee_id, &today).await? {
        if record.clock_in.is_none() {
            return Ok(Redirect::to("/attendance?err=not_clocked_in").into_response());
        }
        if record.clock_out.is_some() {
            return Ok(Redirect::to("/attendance?err=already_out").into_response());
        }
    } else {
        return Ok(Redirect::to("/attendance?err=not_clocked_in").into_response());
    }
    let time = now_hhmm();
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    let updated = state
        .db
        .clock_out(employee_id, &today, &time, &actor)
        .await?;
    if updated {
        Ok(Redirect::to("/attendance?ok=clock_out_ok").into_response())
    } else {
        Ok(Redirect::to("/attendance?err=already_out").into_response())
    }
}

#[derive(askama::Template)]
#[template(path = "attendance.html")]
struct AttendanceTemplate {
    i18n: I18n,
    chrome: Chrome,
    today_label: String,
    record: Option<AttendanceRow>,
    history: Vec<AttendanceRow>,
    summary: AttendanceSummary,
    month_label: String,
    flash: Option<Flash>,
}

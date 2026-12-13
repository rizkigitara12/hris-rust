//! Modul cuti: saldo, pengajuan, pembatalan, dan persetujuan atasan/HR.

use crate::auth::CsrfForm;
use crate::error::{AppError, AppResult};
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, CurrentUser, Flash, FlashQuery, SelectOption, parse_date, parse_id};
use askama::Template;
use axum::extract::{Path, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Extension, Form};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use hris_db::{Actor, LeaveBalanceRow, LeaveRequestRow};
use hris_domain::{LeaveBalance, LeaveError, validate_request};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct LeaveQuery {
    #[serde(flatten)]
    pub flash: FlashQuery,
}

#[derive(Debug, Deserialize)]
pub struct LeaveForm {
    #[serde(default)]
    pub csrf: String,
    #[serde(default)]
    pub leave_type_id: String,
    #[serde(default)]
    pub start_date: String,
    #[serde(default)]
    pub end_date: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
struct LeaveFormView {
    leave_type_id: String,
    start_date: String,
    end_date: String,
    reason: String,
}

fn next_workday(today: NaiveDate) -> NaiveDate {
    match today.weekday() {
        Weekday::Sat => today + Duration::days(2),
        Weekday::Sun => today + Duration::days(1),
        _ => today,
    }
}

pub async fn index(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(query): Query<LeaveQuery>,
) -> AppResult<Response> {
    let i18n = I18n::new(lang);
    let Some(employee_id) = user.employee_id else {
        return Ok(Redirect::to("/approvals").into_response());
    };
    let chrome = Chrome::new(&user, &i18n, "/leave");
    let year = Local::now().year();
    let balances = state.db.leave_balances(employee_id, year).await?;
    let requests = state.db.leave_history(employee_id, "", 50).await?;
    let template = LeaveIndexTemplate {
        i18n,
        chrome,
        balances,
        requests,
        year,
        flash: query.flash.resolve(&i18n),
    };
    Ok(Html(template.render()?).into_response())
}

pub async fn new_page(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, &i18n, "/leave/new");
    let employee_id = user.employee_id.ok_or(AppError::Forbidden)?;
    let year = Local::now().year();
    let balances = state.db.leave_balances(employee_id, year).await?;
    let start = next_workday(Local::now().date_naive());
    let view = LeaveFormView {
        leave_type_id: balances
            .first()
            .map(|balance| balance.leave_type_id.to_string())
            .unwrap_or_default(),
        start_date: start.format("%Y-%m-%d").to_string(),
        end_date: start.format("%Y-%m-%d").to_string(),
        reason: String::new(),
    };
    let options = balance_options(&i18n, &balances, &view.leave_type_id);
    let template = LeaveFormTemplate {
        i18n,
        chrome,
        view,
        options,
        error: None,
        year,
        has_balance: !balances.is_empty(),
        flash: None,
    };
    Ok(Html(template.render()?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Form(form): Form<LeaveForm>,
) -> AppResult<Response> {
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let employee_id = user.employee_id.ok_or(AppError::Forbidden)?;
    let i18n = I18n::new(lang);
    let view = LeaveFormView {
        leave_type_id: form.leave_type_id.clone(),
        start_date: form.start_date.clone(),
        end_date: form.end_date.clone(),
        reason: form.reason.trim().to_string(),
    };
    let year = Local::now().year();
    let balances = state.db.leave_balances(employee_id, year).await?;

    let Some(type_id) = parse_id(&form.leave_type_id) else {
        return rerender_form(
            &state,
            &user,
            &i18n,
            view,
            &balances,
            i18n.t("leave.invalid_range"),
            year,
        )
        .await;
    };
    let (Some(start), Some(end)) = (parse_date(&form.start_date), parse_date(&form.end_date))
    else {
        return rerender_form(
            &state,
            &user,
            &i18n,
            view,
            &balances,
            i18n.t("flash.invalid_date"),
            year,
        )
        .await;
    };
    let days = match validate_request(start, end, &form.reason) {
        Ok(days) => days,
        Err(error) => {
            return rerender_form(
                &state,
                &user,
                &i18n,
                view,
                &balances,
                &leave_error_message(&i18n, error),
                year,
            )
            .await;
        }
    };
    let Some(balance) = balances.iter().find(|row| row.leave_type_id == type_id) else {
        return rerender_form(
            &state,
            &user,
            &i18n,
            view,
            &balances,
            i18n.t("leave.insufficient"),
            year,
        )
        .await;
    };
    let domain_balance = LeaveBalance {
        entitled: balance.entitled,
        used: balance.used,
    };
    if domain_balance.ensure_available(days).is_err() {
        return rerender_form(
            &state,
            &user,
            &i18n,
            view,
            &balances,
            i18n.t("leave.insufficient"),
            year,
        )
        .await;
    }

    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    match state
        .db
        .create_leave_request(
            employee_id,
            type_id,
            &start.format("%Y-%m-%d").to_string(),
            &end.format("%Y-%m-%d").to_string(),
            form.reason.trim(),
            start.year(),
            &actor,
        )
        .await
    {
        Ok(_) => Ok(Redirect::to("/leave?ok=leave_created").into_response()),
        Err(hris_db::DbError::InsufficientBalance) => {
            rerender_form(
                &state,
                &user,
                &i18n,
                view,
                &balances,
                i18n.t("leave.insufficient"),
                year,
            )
            .await
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn cancel(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let employee_id = user.employee_id.ok_or(AppError::Forbidden)?;
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    match state.db.cancel_leave(id, employee_id, &actor).await {
        Ok(()) => Ok(Redirect::to("/leave?ok=leave_cancelled").into_response()),
        Err(hris_db::DbError::InvalidState) | Err(hris_db::DbError::NotFound) => {
            Ok(Redirect::to("/leave?err=not_found").into_response())
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn approvals(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(query): Query<LeaveQuery>,
) -> AppResult<Html<String>> {
    if !user.can_approve() {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, &i18n, "/approvals");
    let pending = state
        .db
        .pending_leave_for(user.employee_id.unwrap_or(0), user.is_hr(), 100)
        .await?;
    let template = ApprovalsTemplate {
        i18n,
        chrome,
        pending,
        flash: query.flash.resolve(&i18n),
    };
    Ok(Html(template.render()?))
}

pub async fn approve(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    decide(&state, &user, id, form, true).await
}

pub async fn reject(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<Response> {
    decide(&state, &user, id, form, false).await
}

async fn decide(
    state: &AppState,
    user: &CurrentUser,
    id: i64,
    form: CsrfForm,
    approve: bool,
) -> AppResult<Response> {
    if !user.can_approve() {
        return Err(AppError::Forbidden);
    }
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let owner = state.db.leave_owner(id).await?.ok_or(AppError::NotFound)?;
    if owner.status != "pending" {
        return Ok(Redirect::to("/approvals?err=not_found").into_response());
    }
    if user.employee_id == Some(owner.employee_id) {
        return Err(AppError::Forbidden);
    }
    if !user.is_hr() && owner.supervisor_id != user.employee_id {
        return Err(AppError::Forbidden);
    }
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    state
        .db
        .decide_leave(id, user.employee_id, approve, &actor)
        .await?;
    let flash = if approve {
        "leave_approved"
    } else {
        "leave_rejected"
    };
    Ok(Redirect::to(&format!("/approvals?ok={flash}")).into_response())
}

fn leave_error_message(i18n: &I18n, error: LeaveError) -> String {
    match error {
        LeaveError::InvalidRange => i18n.t("leave.invalid_range").to_string(),
        LeaveError::ReasonTooShort => i18n.t("leave.reason_short").to_string(),
        LeaveError::InsufficientBalance { .. } => i18n.t("leave.insufficient").to_string(),
        LeaveError::NotPending => i18n.t("flash.not_found").to_string(),
        LeaveError::InvalidTransition => i18n.t("leave.cannot_cancel").to_string(),
    }
}

fn balance_options(i18n: &I18n, balances: &[LeaveBalanceRow], selected: &str) -> Vec<SelectOption> {
    balances
        .iter()
        .map(|balance| {
            let name = if i18n.is_id() {
                &balance.name_id
            } else {
                &balance.name_en
            };
            let remaining = (balance.entitled - balance.used).max(0);
            SelectOption::new(
                balance.leave_type_id,
                format!(
                    "{name} · {} {remaining} {}",
                    i18n.t("leave.remaining_days"),
                    i18n.t("common.days")
                ),
                selected == balance.leave_type_id.to_string(),
            )
        })
        .collect()
}

async fn rerender_form(
    _state: &AppState,
    user: &CurrentUser,
    i18n: &I18n,
    view: LeaveFormView,
    balances: &[LeaveBalanceRow],
    error: &str,
    year: i32,
) -> AppResult<Response> {
    let chrome = Chrome::new(user, i18n, "/leave/new");
    let options = balance_options(i18n, balances, &view.leave_type_id);
    let template = LeaveFormTemplate {
        i18n: *i18n,
        chrome,
        view,
        options,
        error: Some(error.to_string()),
        year,
        has_balance: !balances.is_empty(),
        flash: None,
    };
    Ok(Html(template.render()?).into_response())
}

#[derive(askama::Template)]
#[template(path = "leave_index.html")]
struct LeaveIndexTemplate {
    i18n: I18n,
    chrome: Chrome,
    balances: Vec<LeaveBalanceRow>,
    requests: Vec<LeaveRequestRow>,
    year: i32,
    flash: Option<Flash>,
}

#[derive(askama::Template)]
#[template(path = "leave_form.html")]
struct LeaveFormTemplate {
    i18n: I18n,
    chrome: Chrome,
    view: LeaveFormView,
    options: Vec<SelectOption>,
    error: Option<String>,
    year: i32,
    has_balance: bool,
    flash: Option<Flash>,
}

#[derive(askama::Template)]
#[template(path = "approvals.html")]
struct ApprovalsTemplate {
    i18n: I18n,
    chrome: Chrome,
    pending: Vec<LeaveRequestRow>,
    flash: Option<Flash>,
}

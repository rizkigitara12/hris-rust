//! Dasbor: ringkasan tim, absensi hari ini, saldo cuti, dan aktivitas.

use crate::error::AppResult;
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, EmployeeView, Flash, FlashQuery};
use askama::Template;
use axum::Extension;
use axum::extract::{Query, State};
use axum::response::Html;
use chrono::Datelike;
use hris_db::{AttendanceRow, AuditRow, DashboardCounts, LeaveBalanceRow, LeaveRequestRow};

pub async fn dashboard(
    State(state): State<AppState>,
    Extension(user): Extension<crate::view::CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, "dashboard", "/dashboard");
    let today = crate::view::today_iso();
    let counts = state.db.dashboard_counts(&today).await?;
    let recent = state
        .db
        .recent_employees(4)
        .await?
        .into_iter()
        .map(EmployeeView::new)
        .collect();
    let today_att = match user.employee_id {
        Some(employee_id) => state.db.attendance_for(employee_id, &today).await?,
        None => None,
    };
    let balance = match user.employee_id {
        Some(employee_id) => state
            .db
            .leave_balances(employee_id, chrono::Local::now().year())
            .await?
            .into_iter()
            .find(|row| row.code == "CT"),
        None => None,
    };
    let pending = if user.can_approve() {
        state
            .db
            .pending_leave_for(user.employee_id.unwrap_or(0), user.is_hr(), 3)
            .await?
    } else {
        Vec::new()
    };
    let audit = state.db.recent_audit(5).await?;
    let present_pct = if counts.employees > 0 {
        (counts.present_today * 100 / counts.employees).min(100)
    } else {
        0
    };

    let template = DashboardTemplate {
        i18n,
        chrome,
        counts,
        recent,
        today_att,
        balance,
        pending,
        audit,
        flash: flash.resolve(&i18n),
        present_pct,
        today_label: i18n.date_long(&today),
    };
    Ok(Html(template.render()?))
}

#[derive(askama::Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    i18n: I18n,
    chrome: Chrome,
    counts: DashboardCounts,
    recent: Vec<EmployeeView>,
    today_att: Option<AttendanceRow>,
    balance: Option<LeaveBalanceRow>,
    pending: Vec<LeaveRequestRow>,
    audit: Vec<AuditRow>,
    flash: Option<Flash>,
    present_pct: i64,
    today_label: String,
}

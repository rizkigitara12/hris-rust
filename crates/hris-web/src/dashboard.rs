//! Dasbor karyawan: profil, kehadiran, pengajuan, dan peringatan.

use crate::error::AppResult;
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, EmployeeView, Flash, FlashQuery};
use askama::Template;
use axum::Extension;
use axum::extract::{Query, State};
use axum::response::Html;
use chrono::Datelike;
use hris_db::{
    AttendanceRow, AttendanceSummary, DashboardCounts, LeaveBalanceRow, LeaveRequestRow,
};

pub async fn dashboard(
    State(state): State<AppState>,
    Extension(user): Extension<crate::view::CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, &i18n, "/dashboard");
    let today = crate::view::today_iso();
    let month = crate::view::month_prefix();
    let year = chrono::Local::now().year();
    let counts = state.db.dashboard_counts(&today).await?;

    let recent_rows = state.db.recent_employees(6).await?;
    let example = recent_rows.first().cloned();
    let profile_row = match user.employee_id {
        Some(employee_id) => state.db.get_employee(employee_id).await?,
        None => example,
    };
    let profile_id = profile_row.as_ref().map(|employee| employee.id);
    let profile = profile_row.map(EmployeeView::new);

    let today_att = match profile_id {
        Some(employee_id) => state.db.attendance_for(employee_id, &today).await?,
        None => None,
    };
    let summary = match profile_id {
        Some(employee_id) => state.db.attendance_summary(employee_id, &month).await?,
        None => AttendanceSummary {
            present_days: 0,
            late_days: 0,
            leave_days: 0,
        },
    };
    let balances = match profile_id {
        Some(employee_id) => state.db.leave_balances(employee_id, year).await?,
        None => Vec::new(),
    };
    let pending = if user.can_approve() {
        state
            .db
            .pending_leave_for(user.employee_id.unwrap_or(0), user.is_hr(), 6)
            .await?
    } else if let Some(employee_id) = user.employee_id {
        state.db.leave_history(employee_id, "pending", 6).await?
    } else {
        Vec::new()
    };
    let pending_total = if user.can_approve() {
        counts.pending_leave
    } else {
        pending.len() as i64
    };
    let recent = recent_rows.into_iter().map(EmployeeView::new).collect();

    let template = DashboardTemplate {
        i18n,
        chrome,
        counts,
        recent,
        profile,
        today_att,
        summary,
        balances,
        pending,
        pending_total,
        flash: flash.resolve(&i18n),
        today_label: i18n.date_long(&today),
        month_label: i18n.month_label(&month),
        year,
        is_example: user.employee_id.is_none(),
    };
    Ok(Html(template.render()?))
}

#[derive(Template)]
#[template(path = "employee_dashboard.html")]
struct DashboardTemplate {
    i18n: I18n,
    chrome: Chrome,
    counts: DashboardCounts,
    recent: Vec<EmployeeView>,
    profile: Option<EmployeeView>,
    today_att: Option<AttendanceRow>,
    summary: AttendanceSummary,
    balances: Vec<LeaveBalanceRow>,
    pending: Vec<LeaveRequestRow>,
    pending_total: i64,
    flash: Option<Flash>,
    today_label: String,
    month_label: String,
    year: i32,
    is_example: bool,
}

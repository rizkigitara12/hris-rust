//! Modul karyawan: daftar, detail, tambah, ubah, soft delete (HR only).

use crate::auth::CsrfForm;
use crate::error::{AppError, AppResult};
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{
    Chrome, CurrentUser, EmployeeView, Flash, FlashQuery, SelectOption, parse_date, parse_id,
};
use askama::Template;
use axum::extract::{Path, Query, State};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::{Extension, Form};
use chrono::{Datelike, Local};
use hris_db::{
    Actor, AttendanceSummary, AuditRow, DepartmentRow, EmployeeRow, LeaveBalanceRow,
    NewEmployeeInput,
};
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct ListQuery {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub dept: String,
    #[serde(default)]
    pub status: String,
    #[serde(flatten)]
    pub flash: FlashQuery,
}

#[derive(Debug, Deserialize)]
pub struct EmployeeForm {
    #[serde(default)]
    pub csrf: String,
    #[serde(default)]
    pub employee_no: String,
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub department_id: String,
    #[serde(default)]
    pub position_id: String,
    #[serde(default)]
    pub supervisor_id: String,
    #[serde(default)]
    pub join_date: String,
    #[serde(default)]
    pub employment_type: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Default, Clone)]
pub struct EmployeeFormView {
    pub employee_no: String,
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub department_id: String,
    pub position_id: String,
    pub supervisor_id: String,
    pub join_date: String,
    pub employment_type: String,
    pub status: String,
}

impl EmployeeFormView {
    fn from_row(row: &EmployeeRow) -> Self {
        Self {
            employee_no: row.employee_no.clone(),
            full_name: row.full_name.clone(),
            email: row.email.clone(),
            phone: row.phone.clone(),
            department_id: row
                .department_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            position_id: row.position_id.map(|id| id.to_string()).unwrap_or_default(),
            supervisor_id: row
                .supervisor_id
                .map(|id| id.to_string())
                .unwrap_or_default(),
            join_date: row.join_date.clone(),
            employment_type: row.employment_type.clone(),
            status: row.status.clone(),
        }
    }

    fn from_form(form: &EmployeeForm) -> Self {
        Self {
            employee_no: form.employee_no.trim().to_string(),
            full_name: form.full_name.trim().to_string(),
            email: form.email.trim().to_string(),
            phone: form.phone.trim().to_string(),
            department_id: form.department_id.clone(),
            position_id: form.position_id.clone(),
            supervisor_id: form.supervisor_id.clone(),
            join_date: form.join_date.clone(),
            employment_type: if form.employment_type.is_empty() {
                "permanent".into()
            } else {
                form.employment_type.clone()
            },
            status: if form.status.is_empty() {
                "active".into()
            } else {
                form.status.clone()
            },
        }
    }
}

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(query): Query<ListQuery>,
) -> AppResult<Html<String>> {
    if !user.can_view_all() {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, "employees", "/employees");
    let department_id = parse_id(&query.dept);
    let rows = state
        .db
        .list_employees(&query.q, department_id, &query.status, 200)
        .await?;
    let departments = state.db.departments().await?;
    let template = ListTemplate {
        i18n,
        chrome,
        employees: rows.into_iter().map(EmployeeView::new).collect(),
        departments,
        q: query.q,
        dept: query.dept,
        status: query.status,
        flash: query.flash.resolve(&i18n),
        total: state.db.count_employees().await?,
    };
    Ok(Html(template.render()?))
}

pub async fn detail(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Path(id): Path<i64>,
    Query(flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let employee = state.db.get_employee(id).await?.ok_or(AppError::NotFound)?;
    if !can_access(&user, &employee) {
        return Err(AppError::Forbidden);
    }
    let chrome = Chrome::new(&user, "employees", "/employees");
    let subordinates = state
        .db
        .subordinates(id)
        .await?
        .into_iter()
        .map(EmployeeView::new)
        .collect();
    let month = crate::view::month_prefix();
    let summary = state.db.attendance_summary(id, &month).await?;
    let balances = state.db.leave_balances(id, Local::now().year()).await?;
    let audit = state.db.audit_for_entity("employee", id, 6).await?;
    let login = state
        .db
        .find_user_by_email(&employee.email)
        .await?
        .map(|user| LoginInfo {
            email: user.email,
            role: i18n.role(&user.role).to_string(),
        });
    let template = DetailTemplate {
        i18n,
        chrome,
        is_self: user.employee_id == Some(employee.id),
        employee: EmployeeView::new(employee),
        subordinates,
        summary,
        balances,
        audit,
        login,
        flash: flash.resolve(&i18n),
        month_label: i18n.month_label(&month),
        can_edit: user.is_hr(),
    };
    Ok(Html(template.render()?))
}

pub async fn new_page(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
) -> AppResult<Html<String>> {
    if !user.is_hr() {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, "employees", "/employees/new");
    let form = EmployeeFormView {
        employment_type: "permanent".into(),
        status: "active".into(),
        join_date: crate::view::today_iso(),
        ..Default::default()
    };
    let options = build_options(&state, &i18n, &form).await?;
    let template = FormTemplate {
        i18n,
        chrome,
        form,
        options,
        error: None,
        action: "/employees".into(),
        flash: None,
        title: i18n.t("emp.new_title").to_string(),
        subtitle: i18n.t("emp.new_subtitle").to_string(),
    };
    Ok(Html(template.render()?))
}

pub async fn create(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Form(form): Form<EmployeeForm>,
) -> AppResult<Response> {
    if !user.is_hr() {
        return Err(AppError::Forbidden);
    }
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let view = EmployeeFormView::from_form(&form);
    let input = match validate_form(&state, &i18n, &view, None).await? {
        Ok(input) => input,
        Err(message) => {
            return Ok(render_form(
                &state,
                &user,
                &i18n,
                view,
                Some(message),
                None,
                i18n.t("emp.new_title"),
                i18n.t("emp.new_subtitle"),
            )
            .await?
            .into_response());
        }
    };
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    let id = state.db.create_employee(&input, &actor).await?;
    Ok(Redirect::to(&format!("/employees/{id}?ok=employee_created")).into_response())
}

pub async fn edit_page(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Path(id): Path<i64>,
) -> AppResult<Html<String>> {
    if !user.is_hr() {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let employee = state.db.get_employee(id).await?.ok_or(AppError::NotFound)?;
    let chrome = Chrome::new(&user, "employees", "/employees");
    let form = EmployeeFormView::from_row(&employee);
    let options = build_options(&state, &i18n, &form).await?;
    let template = FormTemplate {
        i18n,
        chrome,
        form,
        options,
        error: None,
        action: format!("/employees/{id}"),
        flash: None,
        title: i18n.t("emp.edit_title").to_string(),
        subtitle: i18n.t("emp.edit_subtitle").to_string(),
    };
    Ok(Html(template.render()?))
}

pub async fn update(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Path(id): Path<i64>,
    Form(form): Form<EmployeeForm>,
) -> AppResult<Response> {
    if !user.is_hr() {
        return Err(AppError::Forbidden);
    }
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    let i18n = I18n::new(lang);
    let view = EmployeeFormView::from_form(&form);
    let input = match validate_form(&state, &i18n, &view, Some(id)).await? {
        Ok(input) => input,
        Err(message) => {
            return Ok(render_form(
                &state,
                &user,
                &i18n,
                view,
                Some(message),
                Some(id),
                i18n.t("emp.edit_title"),
                i18n.t("emp.edit_subtitle"),
            )
            .await?
            .into_response());
        }
    };
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    state.db.update_employee(id, &input, &actor).await?;
    Ok(Redirect::to(&format!("/employees/{id}?ok=employee_updated")).into_response())
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(_lang): Extension<Lang>,
    Path(id): Path<i64>,
    Form(form): Form<CsrfForm>,
) -> AppResult<axum::response::Response> {
    if !user.is_hr() {
        return Err(AppError::Forbidden);
    }
    if !user.verify_csrf(&form.csrf) {
        return Err(AppError::Forbidden);
    }
    if user.employee_id == Some(id) {
        return Ok(
            Redirect::to(&format!("/employees/{id}?err=cannot_delete_self")).into_response(),
        );
    }
    let employee = state.db.get_employee(id).await?.ok_or(AppError::NotFound)?;
    let actor = Actor {
        user_id: Some(user.id),
        name: user.actor_name(),
    };
    state.db.soft_delete_employee(employee.id, &actor).await?;
    Ok(Redirect::to("/employees?ok=employee_deleted").into_response())
}

fn can_access(user: &CurrentUser, employee: &EmployeeRow) -> bool {
    if user.is_hr() {
        return true;
    }
    if user.employee_id == Some(employee.id) {
        return true;
    }
    user.role == hris_domain::Role::Manager && employee.supervisor_id == user.employee_id
}

#[derive(Debug)]
struct LoginInfo {
    email: String,
    role: String,
}

#[derive(Debug)]
struct EmployeeOptions {
    departments: Vec<SelectOption>,
    positions: Vec<SelectOption>,
    supervisors: Vec<SelectOption>,
    employments: Vec<SelectOption>,
    statuses: Vec<SelectOption>,
}

async fn build_options(
    state: &AppState,
    i18n: &I18n,
    form: &EmployeeFormView,
) -> AppResult<EmployeeOptions> {
    let departments = state
        .db
        .departments()
        .await?
        .into_iter()
        .map(|dept: DepartmentRow| {
            SelectOption::new(
                dept.id,
                format!("{} ({})", dept.name, dept.code),
                form.department_id == dept.id.to_string(),
            )
        })
        .collect();
    let positions = state
        .db
        .positions()
        .await?
        .into_iter()
        .map(|position| {
            SelectOption::new(
                position.id,
                position.name,
                form.position_id == position.id.to_string(),
            )
        })
        .collect();
    let supervisors = state
        .db
        .list_employees("", None, "active", 200)
        .await?
        .into_iter()
        .filter(|employee| Some(employee.id) != parse_id(&form.supervisor_id))
        .map(|employee| {
            SelectOption::new(
                employee.id,
                format!("{} · {}", employee.full_name, employee.employee_no),
                form.supervisor_id == employee.id.to_string(),
            )
        })
        .collect();
    let employments = ["permanent", "contract", "intern"]
        .into_iter()
        .map(|value| {
            SelectOption::new(value, i18n.employment(value), form.employment_type == value)
        })
        .collect();
    let statuses = ["active", "inactive", "terminated"]
        .into_iter()
        .map(|value| SelectOption::new(value, i18n.employee_status(value), form.status == value))
        .collect();
    Ok(EmployeeOptions {
        departments,
        positions,
        supervisors,
        employments,
        statuses,
    })
}

async fn validate_form(
    state: &AppState,
    i18n: &I18n,
    view: &EmployeeFormView,
    employee_id: Option<i64>,
) -> AppResult<Result<NewEmployeeInput, String>> {
    let name = view.full_name.trim();
    if name.len() < 3 {
        return Ok(Err(i18n.t("flash.name_required").to_string()));
    }
    if !hris_domain::validate_email(&view.email) {
        return Ok(Err(i18n.t("flash.invalid_email").to_string()));
    }
    if !hris_domain::validate_employee_no(&view.employee_no) {
        return Ok(Err(i18n.t("flash.invalid_employee_no").to_string()));
    }
    if !hris_domain::validate_phone(&view.phone) {
        return Ok(Err(i18n.t("flash.invalid_phone").to_string()));
    }
    let Some(join_date) = parse_date(&view.join_date) else {
        return Ok(Err(i18n.t("flash.invalid_date").to_string()));
    };
    if join_date > Local::now().date_naive() {
        return Ok(Err(i18n.t("flash.future_join_date").to_string()));
    }
    let email = hris_domain::normalize_email(&view.email);
    if let Some(existing) = state.db.employee_by_email(&email).await?
        && Some(existing.id) != employee_id
    {
        return Ok(Err(i18n.t("flash.email_exists").to_string()));
    }
    let employment_type = match view.employment_type.as_str() {
        "contract" => "contract",
        "intern" => "intern",
        _ => "permanent",
    };
    let status = match view.status.as_str() {
        "inactive" => "inactive",
        "terminated" => "terminated",
        _ => "active",
    };
    Ok(Ok(NewEmployeeInput {
        employee_no: view.employee_no.trim().to_uppercase(),
        full_name: name.to_string(),
        email,
        phone: view.phone.trim().to_string(),
        department_id: parse_id(&view.department_id),
        position_id: parse_id(&view.position_id),
        supervisor_id: parse_id(&view.supervisor_id),
        join_date: join_date.format("%Y-%m-%d").to_string(),
        employment_type: employment_type.into(),
        status: status.into(),
    }))
}

#[allow(clippy::too_many_arguments)]
async fn render_form(
    state: &AppState,
    user: &CurrentUser,
    i18n: &I18n,
    form: EmployeeFormView,
    error: Option<String>,
    employee_id: Option<i64>,
    title: &str,
    subtitle: &str,
) -> AppResult<Html<String>> {
    let chrome = Chrome::new(user, "employees", "/employees");
    let options = build_options(state, i18n, &form).await?;
    let template = FormTemplate {
        i18n: *i18n,
        chrome,
        form,
        options,
        error,
        action: match employee_id {
            Some(id) => format!("/employees/{id}"),
            None => "/employees".to_string(),
        },
        flash: None,
        title: title.to_string(),
        subtitle: subtitle.to_string(),
    };
    Ok(Html(template.render()?))
}

#[derive(askama::Template)]
#[template(path = "employees_list.html")]
struct ListTemplate {
    i18n: I18n,
    chrome: Chrome,
    employees: Vec<EmployeeView>,
    departments: Vec<DepartmentRow>,
    q: String,
    dept: String,
    status: String,
    flash: Option<Flash>,
    total: i64,
}

#[derive(askama::Template)]
#[template(path = "employees_form.html")]
struct FormTemplate {
    i18n: I18n,
    chrome: Chrome,
    form: EmployeeFormView,
    options: EmployeeOptions,
    error: Option<String>,
    action: String,
    flash: Option<Flash>,
    title: String,
    subtitle: String,
}

#[derive(askama::Template)]
#[template(path = "employees_detail.html")]
struct DetailTemplate {
    i18n: I18n,
    chrome: Chrome,
    is_self: bool,
    employee: EmployeeView,
    subordinates: Vec<EmployeeView>,
    summary: AttendanceSummary,
    balances: Vec<LeaveBalanceRow>,
    audit: Vec<AuditRow>,
    login: Option<LoginInfo>,
    flash: Option<Flash>,
    month_label: String,
    can_edit: bool,
}

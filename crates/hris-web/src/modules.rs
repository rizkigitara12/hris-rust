//! Halaman modul: organisasi (data nyata) dan kerangka modul lain.

use crate::error::AppResult;
use crate::i18n::{I18n, Lang};
use crate::state::AppState;
use crate::view::{Chrome, CurrentUser, Flash, FlashQuery};
use askama::Template;
use axum::Extension;
use axum::extract::{Path, Query, State};
use axum::response::Html;

pub async fn organization(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Query(_flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let chrome = Chrome::new(&user, &i18n, "/organization");
    let departments = state.db.departments().await?;
    let positions = state.db.positions().await?;
    let employees = state.db.list_employees("", None, "active", 500).await?;
    let department_names: std::collections::HashMap<i64, String> = departments
        .iter()
        .map(|dept| (dept.id, dept.name.clone()))
        .collect();
    let total_departments = departments.len();
    let department_rows: Vec<DepartmentView> = departments
        .into_iter()
        .map(|dept| {
            let position_count = positions
                .iter()
                .filter(|position| position.department_id == Some(dept.id))
                .count();
            let employee_count = employees
                .iter()
                .filter(|employee| employee.department_id == Some(dept.id))
                .count();
            DepartmentView {
                code: dept.code,
                name: dept.name,
                position_count,
                employee_count,
            }
        })
        .collect();
    let position_rows: Vec<PositionView> = positions
        .into_iter()
        .map(|position| PositionView {
            code: position.code,
            name: position.name,
            department: position
                .department_id
                .and_then(|id| department_names.get(&id).cloned())
                .unwrap_or_else(|| "—".into()),
        })
        .collect();

    let template = OrganizationTemplate {
        i18n,
        chrome,
        department_rows,
        position_rows,
        total_departments,
        flash: None,
    };
    Ok(Html(template.render()?))
}

pub async fn staging_root(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Path(module): Path<String>,
    Query(_flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    staging(state, user, lang, module, None).await
}

pub async fn staging_page(
    State(state): State<AppState>,
    Extension(user): Extension<CurrentUser>,
    Extension(lang): Extension<Lang>,
    Path((module, page)): Path<(String, String)>,
    Query(_flash): Query<FlashQuery>,
) -> AppResult<Html<String>> {
    staging(state, user, lang, module, Some(page)).await
}

async fn staging(
    _state: AppState,
    user: CurrentUser,
    lang: Lang,
    module: String,
    page: Option<String>,
) -> AppResult<Html<String>> {
    let i18n = I18n::new(lang);
    let key = if crate::menu::MODULES.iter().any(|item| item.key == module) {
        module.as_str()
    } else {
        "employee"
    };
    if !crate::menu::can_access(user.role, key) {
        return Err(crate::error::AppError::Forbidden);
    }
    let path = match &page {
        Some(page) => format!("/modules/{key}/{page}"),
        None => format!("/modules/{key}"),
    };
    let chrome = Chrome::new(&user, &i18n, &path);
    let title = page
        .as_deref()
        .map(|page| {
            crate::menu::module_by_key(key)
                .nodes
                .iter()
                .find(|node| node.path.ends_with(&format!("/{page}")))
                .map(|node| {
                    if i18n.is_id() {
                        node.label_id.to_string()
                    } else {
                        node.label_en.to_string()
                    }
                })
                .unwrap_or_else(|| humanize(page))
        })
        .unwrap_or_else(|| crate::menu::module_title(&i18n, key));
    let template = StagingTemplate {
        i18n,
        chrome,
        title,
        flash: None,
    };
    Ok(Html(template.render()?))
}

fn humanize(value: &str) -> String {
    value
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Debug)]
pub struct DepartmentView {
    pub code: String,
    pub name: String,
    pub position_count: usize,
    pub employee_count: usize,
}

#[derive(Debug)]
pub struct PositionView {
    pub code: String,
    pub name: String,
    pub department: String,
}

#[derive(Template)]
#[template(path = "organization.html")]
struct OrganizationTemplate {
    i18n: I18n,
    chrome: Chrome,
    department_rows: Vec<DepartmentView>,
    position_rows: Vec<PositionView>,
    total_departments: usize,
    flash: Option<Flash>,
}

#[derive(Template)]
#[template(path = "module_staging.html")]
struct StagingTemplate {
    i18n: I18n,
    chrome: Chrome,
    title: String,
    flash: Option<Flash>,
}

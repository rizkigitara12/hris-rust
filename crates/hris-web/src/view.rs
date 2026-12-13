//! Konteks tampilan: pengguna aktif, chrome layout, dan helper format.

use crate::i18n::I18n;
use chrono::Local;
use hris_db::EmployeeRow;
use hris_domain::Role;
use serde::Deserialize;
use std::str::FromStr;
#[derive(Debug, Clone)]
pub struct CurrentUser {
    pub id: i64,
    pub full_name: String,
    pub role: Role,
    pub employee_id: Option<i64>,
    pub csrf: String,
}

impl CurrentUser {
    pub fn is_hr(&self) -> bool {
        self.role.can_manage_employees()
    }

    pub fn can_approve(&self) -> bool {
        self.role.can_approve_leave()
    }

    pub fn can_view_all(&self) -> bool {
        self.role.can_view_all_employees()
    }

    pub fn verify_csrf(&self, token: &str) -> bool {
        constant_time_eq(self.csrf.as_bytes(), token.as_bytes())
    }

    pub fn actor_name(&self) -> String {
        self.full_name.clone()
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

#[derive(Debug, Clone)]
pub struct Chrome {
    pub name: String,
    pub role: String,
    pub csrf: String,
    pub path: String,
    pub today: String,
    pub now: String,
    pub is_hr: bool,
    pub can_approve: bool,
    pub can_view_all: bool,
    pub employee_linked: bool,
    pub modules: Vec<crate::menu::ModuleLink>,
    pub submenu: Vec<crate::menu::SubmenuLink>,
    pub module_title: String,
    pub module_subtitle: String,
}

impl Chrome {
    pub fn new(user: &CurrentUser, i18n: &I18n, path: &str) -> Self {
        let now = Local::now();
        let active = crate::menu::active_key(path);
        let mut submenu = crate::menu::submenu_links(i18n, active, path);
        if !user.can_view_all() {
            submenu.retain(|item| {
                item.path == "/dashboard"
                    || item.path == "/modules/employee/leave-history"
                    || (!item.path.starts_with("/employees")
                        && !item.path.starts_with("/modules/employee/"))
            });
        }
        if !user.can_approve() {
            submenu.retain(|item| item.path != "/approvals");
        }
        Self {
            name: user.full_name.clone(),
            role: user.role.as_str().to_string(),
            csrf: user.csrf.clone(),
            path: path.to_string(),
            today: now.format("%Y-%m-%d").to_string(),
            now: now.format("%H:%M").to_string(),
            is_hr: user.is_hr(),
            can_approve: user.can_approve(),
            can_view_all: user.can_view_all(),
            employee_linked: user.employee_id.is_some(),
            modules: crate::menu::module_links(i18n, active, user.role),
            submenu,
            module_title: crate::menu::module_title(i18n, active),
            module_subtitle: crate::menu::module_subtitle(i18n, active),
        }
    }

    pub fn initials(&self) -> String {
        let mut parts = self.name.split_whitespace();
        let first = parts.next().unwrap_or("?").chars().next().unwrap_or('?');
        let last = parts
            .last()
            .and_then(|part| part.chars().next())
            .unwrap_or(' ');
        format!("{}{}", first.to_uppercase(), last.to_uppercase())
            .trim()
            .to_string()
    }

    pub fn first_name(&self) -> String {
        self.name
            .split_whitespace()
            .next()
            .unwrap_or(&self.name)
            .to_string()
    }
}

#[derive(Debug, Clone)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub selected: bool,
}

impl SelectOption {
    pub fn new(value: impl ToString, label: impl Into<String>, selected: bool) -> Self {
        Self {
            value: value.to_string(),
            label: label.into(),
            selected,
        }
    }
}

/// Label jabatan + departemen untuk baris karyawan.
pub fn position_label(employee: &EmployeeRow) -> String {
    let position = employee.position_name.clone().unwrap_or_else(|| "—".into());
    match &employee.department_name {
        Some(dept) => format!("{position} · {dept}"),
        None => position,
    }
}

pub fn parse_id(value: &str) -> Option<i64> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        i64::from_str(value).ok()
    }
}

pub fn parse_date(value: &str) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d").ok()
}

pub fn today_iso() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn month_prefix() -> String {
    Local::now().format("%Y-%m").to_string()
}

pub fn now_hhmm() -> String {
    Local::now().format("%H:%M").to_string()
}

#[derive(Debug, Deserialize, Default)]
pub struct FlashQuery {
    #[serde(default)]
    pub ok: Option<String>,
    #[serde(default)]
    pub err: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Flash {
    pub kind: &'static str,
    pub message: String,
}

impl FlashQuery {
    pub fn resolve(&self, i18n: &I18n) -> Option<Flash> {
        if let Some(code) = &self.ok
            && let Some(message) = i18n.flash(code)
        {
            return Some(Flash {
                kind: "success",
                message,
            });
        }
        if let Some(code) = &self.err
            && let Some(message) = i18n.flash(code)
        {
            return Some(Flash {
                kind: "danger",
                message,
            });
        }
        None
    }
}

/// Baris karyawan siap tampil (inisial + label jabatan).
#[derive(Debug, Clone)]
pub struct EmployeeView {
    pub employee: EmployeeRow,
    pub initials: String,
    pub position: String,
}

impl EmployeeView {
    pub fn new(employee: EmployeeRow) -> Self {
        let initials = initials_of(&employee.full_name);
        let position = position_label(&employee);
        Self {
            employee,
            initials,
            position,
        }
    }
}

pub fn initials_of(name: &str) -> String {
    let mut parts = name.split_whitespace();
    let first = parts.next().unwrap_or("?").chars().next().unwrap_or('?');
    let last = parts
        .last()
        .and_then(|part| part.chars().next())
        .unwrap_or(' ');
    format!("{}{}", first.to_uppercase(), last.to_uppercase())
        .trim()
        .to_string()
}

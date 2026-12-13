//! Baris database yang dipetakan ke struct Rust.

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct UserRow {
    pub id: i64,
    pub email: String,
    pub password_hash: String,
    pub role: String,
    pub full_name: String,
    pub employee_id: Option<i64>,
    pub is_active: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct EmployeeRow {
    pub id: i64,
    pub employee_no: String,
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub department_id: Option<i64>,
    pub department_name: Option<String>,
    pub position_id: Option<i64>,
    pub position_name: Option<String>,
    pub supervisor_id: Option<i64>,
    pub supervisor_name: Option<String>,
    pub join_date: String,
    pub employment_type: String,
    pub status: String,
    pub is_dummy: bool,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DepartmentRow {
    pub id: i64,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct PositionRow {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub department_id: Option<i64>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AttendanceRow {
    pub id: i64,
    pub employee_id: i64,
    pub work_date: String,
    pub clock_in: Option<String>,
    pub clock_out: Option<String>,
    pub status: String,
    pub source: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LeaveBalanceRow {
    pub leave_type_id: i64,
    pub code: String,
    pub name_id: String,
    pub name_en: String,
    pub entitled: i64,
    pub used: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LeaveRequestRow {
    pub id: i64,
    pub employee_id: i64,
    pub employee_name: String,
    pub leave_code: String,
    pub leave_name_id: String,
    pub leave_name_en: String,
    pub start_date: String,
    pub end_date: String,
    pub days: i64,
    pub reason: String,
    pub status: String,
    pub approver_id: Option<i64>,
    pub approver_name: Option<String>,
    pub created_at: String,
}

impl LeaveBalanceRow {
    pub fn remaining(&self) -> i64 {
        (self.entitled - self.used).max(0)
    }
}

impl LeaveRequestRow {
    pub fn initials(&self) -> String {
        let mut parts = self.employee_name.split_whitespace();
        let first = parts.next().unwrap_or("?").chars().next().unwrap_or('?');
        let last = parts
            .last()
            .and_then(|part| part.chars().next())
            .unwrap_or(' ');
        format!("{}{}", first.to_uppercase(), last.to_uppercase())
            .trim()
            .to_string()
    }
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AuditRow {
    pub id: i64,
    pub actor_name: String,
    pub action: String,
    pub entity: String,
    pub entity_id: Option<i64>,
    pub detail: String,
    pub created_at: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DashboardCounts {
    pub employees: i64,
    pub present_today: i64,
    pub pending_leave: i64,
    pub active_contracts: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct AttendanceSummary {
    pub present_days: i64,
    pub late_days: i64,
    pub leave_days: i64,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct LeaveOwner {
    pub employee_id: i64,
    pub supervisor_id: Option<i64>,
    pub status: String,
}

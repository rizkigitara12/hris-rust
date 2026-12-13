//! Akses data PostgreSQL satu database `alr46_hris`, banyak schema.
//! Schema: `alr46_tbl`, `alr46_org`, `alr46_emp`, `alr46_adm`, `alr46_att`.

use chrono::{Datelike, Local};
use hris_domain::{LeaveError, LeaveStatus, total_days};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Row};
use thiserror::Error;

use crate::models::*;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("kesalahan database: {0}")]
    Sqlx(#[from] sqlx::Error),
    #[error("kesalahan migrasi: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
    #[error("saldo cuti tidak mencukupi")]
    InsufficientBalance,
    #[error("data tidak ditemukan")]
    NotFound,
    #[error("status pengajuan tidak valid untuk aksi ini")]
    InvalidState,
    #[error("konfigurasi database: {0}")]
    Config(String),
    #[error("seed gagal: {0}")]
    Seed(String),
}

impl From<LeaveError> for DbError {
    fn from(_: LeaveError) -> Self {
        Self::InvalidState
    }
}

#[derive(Debug, Clone)]
pub struct DbConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub database: String,
}

impl Default for DbConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 5432,
            user: "alrust".into(),
            password: "Albil12#".into(),
            database: "alr46_hris".into(),
        }
    }
}

impl DbConfig {
    pub fn from_env() -> Self {
        let default = Self::default();
        Self {
            host: std::env::var("HRIS_DB_HOST").unwrap_or(default.host),
            port: std::env::var("HRIS_DB_PORT")
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(default.port),
            user: std::env::var("HRIS_DB_USER").unwrap_or(default.user),
            password: std::env::var("HRIS_DB_PASSWORD").unwrap_or(default.password),
            database: std::env::var("HRIS_DB_NAME").unwrap_or(default.database),
        }
    }

    pub fn options(&self, database: &str) -> PgConnectOptions {
        PgConnectOptions::new()
            .host(&self.host)
            .port(self.port)
            .username(&self.user)
            .password(&self.password)
            .database(database)
    }
}

#[derive(Debug, Clone)]
pub struct Actor {
    pub user_id: Option<i64>,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct NewEmployeeInput {
    pub employee_no: String,
    pub full_name: String,
    pub email: String,
    pub phone: String,
    pub department_id: Option<i64>,
    pub position_id: Option<i64>,
    pub supervisor_id: Option<i64>,
    pub join_date: String,
    pub employment_type: String,
    pub status: String,
}

#[derive(Clone)]
pub struct Db {
    pub(crate) pool: PgPool,
    pub config: DbConfig,
}

fn split_name(full_name: &str) -> (String, Option<String>, Option<String>) {
    let parts: Vec<&str> = full_name.split_whitespace().collect();
    match parts.as_slice() {
        [] => ("Tanpa Nama".into(), None, None),
        [one] => (one.to_string(), None, None),
        [first, last] => (first.to_string(), None, Some(last.to_string())),
        [first, middle @ .., last] => (
            first.to_string(),
            Some(middle.join(" ")),
            Some(last.to_string()),
        ),
    }
}

async fn ensure_database(config: &DbConfig) -> Result<(), DbError> {
    if config.database == "postgres" {
        return Ok(());
    }
    if !config
        .database
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return Err(DbError::Config("nama database tidak valid".into()));
    }
    let admin = PgPoolOptions::new()
        .max_connections(1)
        .connect_with(config.options("postgres"))
        .await
        .map_err(|error| {
            DbError::Config(format!("tidak dapat terhubung ke PostgreSQL: {error}"))
        })?;
    let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM pg_database WHERE datname = $1")
        .bind(&config.database)
        .fetch_optional(&admin)
        .await?;
    if exists.is_none() {
        sqlx::query(&format!("CREATE DATABASE \"{}\"", config.database))
            .execute(&admin)
            .await?;
    }
    admin.close().await;
    Ok(())
}

impl Db {
    pub async fn connect_from_env() -> Result<Self, DbError> {
        Self::connect(DbConfig::from_env()).await
    }

    pub async fn connect(config: DbConfig) -> Result<Self, DbError> {
        ensure_database(&config).await?;
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .connect_with(config.options(&config.database))
            .await
            .map_err(|error| {
                DbError::Config(format!(
                    "tidak dapat terhubung ke database {}: {error}",
                    config.database
                ))
            })?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool, config })
    }

    pub fn database_names(&self) -> Vec<String> {
        vec![self.config.database.clone()]
    }

    pub async fn health(&self) -> Result<(), DbError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    // ---------- Auth ----------

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM alr46_adm.users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_user_by_id(&self, id: i64) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM alr46_adm.users WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Update waktu login terakhir (dipanggil setelah login sukses).
    pub async fn touch_login(&self, user_id: i64) -> Result<(), DbError> {
        sqlx::query("UPDATE alr46_adm.users SET last_login_at = now() WHERE id = $1")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // ---------- Master data ----------

    pub async fn departments(&self) -> Result<Vec<DepartmentRow>, DbError> {
        let rows = sqlx::query_as::<_, DepartmentRow>(
            "SELECT id, code, name_id AS name FROM alr46_org.departments
             WHERE is_active ORDER BY name_id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn positions(&self) -> Result<Vec<PositionRow>, DbError> {
        let rows = sqlx::query_as::<_, PositionRow>(
            "SELECT id, code, title_id AS name, department_id FROM alr46_org.positions
             WHERE is_active ORDER BY title_id",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    // ---------- Karyawan ----------

    const EMPLOYEE_SELECT: &'static str = "SELECT e.id, e.empid AS employee_no, e.full_name,
            e.email, e.phone, e.department_id, d.name_id AS department_name,
            e.position_id, p.title_id AS position_name, e.supervisor_id,
            s.full_name AS supervisor_name, to_char(e.join_date, 'YYYY-MM-DD') AS join_date,
            e.employment_type, e.status, e.is_dummy
        FROM alr46_emp.employees e
        LEFT JOIN alr46_org.departments d ON d.id = e.department_id
        LEFT JOIN alr46_org.positions p ON p.id = e.position_id
        LEFT JOIN alr46_emp.employees s ON s.id = e.supervisor_id";

    pub async fn list_employees(
        &self,
        search: &str,
        department_id: Option<i64>,
        status: &str,
        limit: i64,
    ) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE e.deleted_at IS NULL
             AND ($1 = '' OR lower(e.full_name) LIKE '%' || lower($1) || '%'
                  OR lower(e.empid) LIKE '%' || lower($1) || '%'
                  OR lower(e.email) LIKE '%' || lower($1) || '%')
             AND ($2::BIGINT IS NULL OR e.department_id = $2)
             AND ($3 = '' OR e.status = $3)
             ORDER BY e.empid LIMIT $4",
            Self::EMPLOYEE_SELECT
        );
        let rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(search)
            .bind(department_id)
            .bind(status)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    pub async fn get_employee(&self, id: i64) -> Result<Option<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE e.id = $1 AND e.deleted_at IS NULL",
            Self::EMPLOYEE_SELECT
        );
        let row = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row)
    }

    pub async fn employee_by_email(&self, email: &str) -> Result<Option<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE lower(e.email) = lower($1) AND e.deleted_at IS NULL",
            Self::EMPLOYEE_SELECT
        );
        let row = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(email)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row)
    }

    pub async fn subordinates(&self, supervisor_id: i64) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE e.supervisor_id = $1 AND e.deleted_at IS NULL ORDER BY e.full_name",
            Self::EMPLOYEE_SELECT
        );
        let rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(supervisor_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    pub async fn create_employee(
        &self,
        input: &NewEmployeeInput,
        actor: &Actor,
    ) -> Result<i64, DbError> {
        let (first, middle, last) = split_name(&input.full_name);
        let mut tx = self.pool.begin().await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO alr46_emp.employees
             (empid, first_name, mid_name, last_name, email, phone, department_id,
              position_id, supervisor_id, join_date, employment_type, status, is_dummy)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10::date, $11, $12, TRUE)
             RETURNING id",
        )
        .bind(&input.employee_no)
        .bind(first)
        .bind(middle)
        .bind(last)
        .bind(&input.email)
        .bind(&input.phone)
        .bind(input.department_id)
        .bind(input.position_id)
        .bind(input.supervisor_id)
        .bind(&input.join_date)
        .bind(&input.employment_type)
        .bind(&input.status)
        .fetch_one(&mut *tx)
        .await?;
        audit_tx(
            &mut tx,
            actor,
            "create",
            "employee",
            Some(id),
            &format!("{} ({})", input.full_name, input.employee_no),
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn update_employee(
        &self,
        id: i64,
        input: &NewEmployeeInput,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let (first, middle, last) = split_name(&input.full_name);
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "UPDATE alr46_emp.employees SET empid = $2, first_name = $3, mid_name = $4,
                 last_name = $5, email = $6, phone = $7, department_id = $8,
                 position_id = $9, supervisor_id = $10, join_date = $11::date,
                 employment_type = $12, status = $13, updated_at = now()
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .bind(&input.employee_no)
        .bind(first)
        .bind(middle)
        .bind(last)
        .bind(&input.email)
        .bind(&input.phone)
        .bind(input.department_id)
        .bind(input.position_id)
        .bind(input.supervisor_id)
        .bind(&input.join_date)
        .bind(&input.employment_type)
        .bind(&input.status)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() == 0 {
            return Err(DbError::NotFound);
        }
        audit_tx(
            &mut tx,
            actor,
            "update",
            "employee",
            Some(id),
            &format!("{} ({})", input.full_name, input.employee_no),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn soft_delete_employee(&self, id: i64, actor: &Actor) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        let name: Option<String> = sqlx::query_scalar(
            "SELECT full_name FROM alr46_emp.employees WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(name) = name else {
            return Err(DbError::NotFound);
        };
        sqlx::query("UPDATE alr46_emp.employees SET deleted_at = now() WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE alr46_adm.users SET is_active = FALSE WHERE employee_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        audit_tx(
            &mut tx,
            actor,
            "delete",
            "employee",
            Some(id),
            &format!("soft delete: {name}"),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn recent_employees(&self, limit: i64) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE e.deleted_at IS NULL ORDER BY e.id DESC LIMIT $1",
            Self::EMPLOYEE_SELECT
        );
        let rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    // ---------- Kehadiran ----------

    pub async fn attendance_for(
        &self,
        employee_id: i64,
        work_date: &str,
    ) -> Result<Option<AttendanceRow>, DbError> {
        let row = sqlx::query_as::<_, AttendanceRow>(
            "SELECT id, employee_id, to_char(work_date, 'YYYY-MM-DD') AS work_date,
                    to_char(time_in, 'HH24:MI') AS clock_in,
                    to_char(time_out, 'HH24:MI') AS clock_out, status, source
             FROM alr46_att.daily_attendance
             WHERE employee_id = $1 AND work_date = $2::date",
        )
        .bind(employee_id)
        .bind(work_date)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn clock_in(
        &self,
        employee_id: i64,
        work_date: &str,
        time: &str,
        late: bool,
        actor: &Actor,
    ) -> Result<bool, DbError> {
        let status = if late { "late" } else { "present" };
        let late_minutes = if late {
            hris_domain::late_minutes("08:00", time)
        } else {
            0
        };
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "INSERT INTO alr46_att.daily_attendance
             (employee_id, empid, work_date, time_in, late_minutes, status, source)
             SELECT id, empid, $2::date, $3::time, $4, $5, 'web'
             FROM alr46_emp.employees WHERE id = $1
             ON CONFLICT (employee_id, work_date) DO NOTHING",
        )
        .bind(employee_id)
        .bind(work_date)
        .bind(time)
        .bind(late_minutes)
        .bind(status)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        audit_tx(
            &mut tx,
            actor,
            "clock_in",
            "attendance",
            Some(employee_id),
            &format!("{work_date} {time} ({status})"),
        )
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    pub async fn clock_out(
        &self,
        employee_id: i64,
        work_date: &str,
        time: &str,
        actor: &Actor,
    ) -> Result<bool, DbError> {
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "UPDATE alr46_att.daily_attendance SET time_out = $3::time
             WHERE employee_id = $1 AND work_date = $2::date
               AND time_in IS NOT NULL AND time_out IS NULL",
        )
        .bind(employee_id)
        .bind(work_date)
        .bind(time)
        .execute(&mut *tx)
        .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        audit_tx(
            &mut tx,
            actor,
            "clock_out",
            "attendance",
            Some(employee_id),
            &format!("{work_date} {time}"),
        )
        .await?;
        tx.commit().await?;
        Ok(true)
    }

    pub async fn attendance_history(
        &self,
        employee_id: i64,
        month_prefix: &str,
    ) -> Result<Vec<AttendanceRow>, DbError> {
        let rows = sqlx::query_as::<_, AttendanceRow>(
            "SELECT id, employee_id, to_char(work_date, 'YYYY-MM-DD') AS work_date,
                    to_char(time_in, 'HH24:MI') AS clock_in,
                    to_char(time_out, 'HH24:MI') AS clock_out, status, source
             FROM alr46_att.daily_attendance
             WHERE employee_id = $1 AND to_char(work_date, 'YYYY-MM') = $2
             ORDER BY work_date DESC",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn attendance_summary(
        &self,
        employee_id: i64,
        month_prefix: &str,
    ) -> Result<AttendanceSummary, DbError> {
        let (present_days, late_days): (i64, i64) = sqlx::query_as(
            "SELECT COUNT(*) FILTER (WHERE time_in IS NOT NULL) AS present_days,
                    COUNT(*) FILTER (WHERE status = 'late') AS late_days
             FROM alr46_att.daily_attendance
             WHERE employee_id = $1 AND to_char(work_date, 'YYYY-MM') = $2",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_one(&self.pool)
        .await?;
        let leave_days: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(days), 0)::BIGINT FROM alr46_att.leave_requests
             WHERE employee_id = $1 AND status = 'approved'
               AND to_char(start_date, 'YYYY-MM') = $2",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_one(&self.pool)
        .await?;
        Ok(AttendanceSummary {
            present_days,
            late_days,
            leave_days,
        })
    }

    // ---------- Cuti ----------

    pub async fn leave_balances(
        &self,
        employee_id: i64,
        year: i32,
    ) -> Result<Vec<LeaveBalanceRow>, DbError> {
        let rows = sqlx::query_as::<_, LeaveBalanceRow>(
            "SELECT b.leave_type_id, t.code, t.name_id, t.name_en,
                    b.entitlement::BIGINT AS entitled, b.used::BIGINT AS used
             FROM alr46_att.leave_balances b
             JOIN alr46_tbl.leave_types t ON t.id = b.leave_type_id
             WHERE b.employee_id = $1 AND b.year = $2
             ORDER BY t.code",
        )
        .bind(employee_id)
        .bind(i64::from(year))
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn leave_history(
        &self,
        employee_id: i64,
        status: &str,
        limit: i64,
    ) -> Result<Vec<LeaveRequestRow>, DbError> {
        let rows = sqlx::query_as::<_, LeaveRequestRow>(&format!(
            "{} WHERE r.employee_id = $1 AND ($2 = '' OR r.status = $2)
                 ORDER BY r.start_date DESC LIMIT $3",
            Self::LEAVE_SELECT
        ))
        .bind(employee_id)
        .bind(status)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    const LEAVE_SELECT: &'static str = "SELECT r.id, r.employee_id,
            e.full_name AS employee_name, t.code AS leave_code,
            t.name_id AS leave_name_id, t.name_en AS leave_name_en,
            to_char(r.start_date, 'YYYY-MM-DD') AS start_date,
            to_char(r.end_date, 'YYYY-MM-DD') AS end_date,
            r.days::BIGINT AS days, r.reason, r.status, r.approver_id,
            a.full_name AS approver_name,
            to_char(r.created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
        FROM alr46_att.leave_requests r
        JOIN alr46_emp.employees e ON e.id = r.employee_id
        JOIN alr46_tbl.leave_types t ON t.id = r.leave_type_id
        LEFT JOIN alr46_emp.employees a ON a.id = r.approver_id";

    pub async fn pending_leave_for(
        &self,
        approver_employee_id: i64,
        can_all: bool,
        limit: i64,
    ) -> Result<Vec<LeaveRequestRow>, DbError> {
        let sql = format!(
            "{} WHERE r.status = 'pending'
             AND ($1 OR e.supervisor_id = $2)
             ORDER BY r.created_at ASC LIMIT $3",
            Self::LEAVE_SELECT
        );
        let rows = sqlx::query_as::<_, LeaveRequestRow>(&sql)
            .bind(can_all)
            .bind(approver_employee_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;
        Ok(rows)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create_leave_request(
        &self,
        employee_id: i64,
        leave_type_id: i64,
        start_date: &str,
        end_date: &str,
        reason: &str,
        year: i32,
        actor: &Actor,
    ) -> Result<i64, DbError> {
        let start = chrono::NaiveDate::parse_from_str(start_date, "%Y-%m-%d")
            .map_err(|_| DbError::InvalidState)?;
        let end = chrono::NaiveDate::parse_from_str(end_date, "%Y-%m-%d")
            .map_err(|_| DbError::InvalidState)?;
        let days = total_days(start, end)?;
        if days <= 0 {
            return Err(DbError::InvalidState);
        }
        let mut tx = self.pool.begin().await?;
        let remaining: Option<i64> = sqlx::query_scalar(
            "SELECT (entitlement - used)::BIGINT FROM alr46_att.leave_balances
             WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3
             FOR UPDATE",
        )
        .bind(employee_id)
        .bind(leave_type_id)
        .bind(i64::from(year))
        .fetch_optional(&mut *tx)
        .await?;
        if days > remaining.unwrap_or(0) {
            return Err(DbError::InsufficientBalance);
        }
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO alr46_att.leave_requests
             (employee_id, empid, leave_type_id, start_date, end_date, days, reason, status)
             SELECT id, empid, $2, $3::date, $4::date, $5, $6, 'pending'
             FROM alr46_emp.employees WHERE id = $1
             RETURNING id",
        )
        .bind(employee_id)
        .bind(leave_type_id)
        .bind(start_date)
        .bind(end_date)
        .bind(days)
        .bind(reason)
        .fetch_one(&mut *tx)
        .await?;
        audit_tx(
            &mut tx,
            actor,
            "leave_request",
            "leave",
            Some(id),
            &format!("{start_date}..{end_date} ({days} hari)"),
        )
        .await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn leave_owner(&self, request_id: i64) -> Result<Option<LeaveOwner>, DbError> {
        let row = sqlx::query_as::<_, LeaveOwner>(
            "SELECT r.employee_id, e.supervisor_id, r.status
             FROM alr46_att.leave_requests r
             JOIN alr46_emp.employees e ON e.id = r.employee_id
             WHERE r.id = $1",
        )
        .bind(request_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn decide_leave(
        &self,
        request_id: i64,
        approver_employee_id: Option<i64>,
        approve: bool,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            "SELECT employee_id, leave_type_id, days::BIGINT AS days, status,
                    to_char(start_date, 'YYYY-MM-DD') AS start_date
             FROM alr46_att.leave_requests WHERE id = $1 FOR UPDATE",
        )
        .bind(request_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            return Err(DbError::NotFound);
        };
        let status: String = row.get("status");
        let employee_id: i64 = row.get("employee_id");
        let leave_type_id: i64 = row.get("leave_type_id");
        let days: i64 = row.get("days");
        let start_date: String = row.get("start_date");
        if LeaveStatus::parse(&status) != Some(LeaveStatus::Pending) {
            return Err(DbError::InvalidState);
        }
        let new_status = if approve { "approved" } else { "rejected" };
        sqlx::query(
            "UPDATE alr46_att.leave_requests
             SET status = $2, approver_id = $3, approved_at = now(), updated_at = now()
             WHERE id = $1",
        )
        .bind(request_id)
        .bind(new_status)
        .bind(approver_employee_id)
        .execute(&mut *tx)
        .await?;

        if approve {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let remaining_after: Option<i64> = sqlx::query_scalar(
                "UPDATE alr46_att.leave_balances SET used = used + $4
                 WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3
                   AND entitlement - used >= $4
                 RETURNING (entitlement - used)::BIGINT",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(i64::from(year))
            .bind(days)
            .fetch_optional(&mut *tx)
            .await?;
            let Some(after) = remaining_after else {
                return Err(DbError::InsufficientBalance);
            };
            sqlx::query(
                "INSERT INTO alr46_att.leave_history
                 (employee_id, leave_type_id, request_id, awal, akhir, delta, ket, created_by)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(request_id)
            .bind(after + days)
            .bind(after)
            .bind(-days)
            .bind(format!("Cuti disetujui oleh {}", actor.name))
            .bind(actor.user_id)
            .execute(&mut *tx)
            .await?;
        }

        audit_tx(
            &mut tx,
            actor,
            if approve {
                "leave_approve"
            } else {
                "leave_reject"
            },
            "leave",
            Some(request_id),
            &format!("{new_status} oleh {}", actor.name),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn cancel_leave(
        &self,
        request_id: i64,
        employee_id: i64,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            "SELECT leave_type_id, days::BIGINT AS days, status,
                    to_char(start_date, 'YYYY-MM-DD') AS start_date
             FROM alr46_att.leave_requests
             WHERE id = $1 AND employee_id = $2 FOR UPDATE",
        )
        .bind(request_id)
        .bind(employee_id)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(row) = row else {
            return Err(DbError::NotFound);
        };
        let status: String = row.get("status");
        let leave_type_id: i64 = row.get("leave_type_id");
        let days: i64 = row.get("days");
        let start_date: String = row.get("start_date");
        let current = LeaveStatus::parse(&status).ok_or(DbError::InvalidState)?;
        if !matches!(current, LeaveStatus::Pending | LeaveStatus::Approved) {
            return Err(DbError::InvalidState);
        }
        sqlx::query(
            "UPDATE alr46_att.leave_requests
             SET status = 'cancelled', updated_at = now() WHERE id = $1",
        )
        .bind(request_id)
        .execute(&mut *tx)
        .await?;
        if current == LeaveStatus::Approved {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let remaining_after: Option<i64> = sqlx::query_scalar(
                "UPDATE alr46_att.leave_balances
                 SET used = GREATEST(0, used - $4)
                 WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3
                 RETURNING (entitlement - used)::BIGINT",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(i64::from(year))
            .bind(days)
            .fetch_optional(&mut *tx)
            .await?;
            if let Some(after) = remaining_after {
                sqlx::query(
                    "INSERT INTO alr46_att.leave_history
                     (employee_id, leave_type_id, request_id, awal, akhir, delta, ket, created_by)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
                )
                .bind(employee_id)
                .bind(leave_type_id)
                .bind(request_id)
                .bind(after - days)
                .bind(after)
                .bind(days)
                .bind(format!("Cuti dibatalkan oleh {}", actor.name))
                .bind(actor.user_id)
                .execute(&mut *tx)
                .await?;
            }
        }
        audit_tx(
            &mut tx,
            actor,
            "leave_cancel",
            "leave",
            Some(request_id),
            &format!("dibatalkan oleh {}", actor.name),
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    // ---------- Dasbor & audit ----------

    pub async fn dashboard_counts(&self, today: &str) -> Result<DashboardCounts, DbError> {
        let row = sqlx::query_as::<_, DashboardCounts>(
            "SELECT
                (SELECT COUNT(*) FROM alr46_emp.employees
                  WHERE deleted_at IS NULL AND status = 'active') AS employees,
                (SELECT COUNT(DISTINCT employee_id) FROM alr46_att.daily_attendance
                  WHERE work_date = $1::date AND time_in IS NOT NULL) AS present_today,
                (SELECT COUNT(*) FROM alr46_att.leave_requests
                  WHERE status = 'pending') AS pending_leave,
                (SELECT COUNT(*) FROM alr46_emp.employees
                  WHERE deleted_at IS NULL AND status = 'active') AS active_contracts",
        )
        .bind(today)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn audit(
        &self,
        actor: &Actor,
        action: &str,
        entity: &str,
        entity_id: Option<i64>,
        detail: &str,
    ) -> Result<(), DbError> {
        let mut tx = self.pool.begin().await?;
        audit_tx(&mut tx, actor, action, entity, entity_id, detail).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn recent_audit(&self, limit: i64) -> Result<Vec<AuditRow>, DbError> {
        let rows = sqlx::query_as::<_, AuditRow>(
            "SELECT id, actor_name, action, table_name AS entity,
                    row_id AS entity_id, detail,
                    to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM alr46_adm.audit_log ORDER BY id DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn audit_for_entity(
        &self,
        entity: &str,
        entity_id: i64,
        limit: i64,
    ) -> Result<Vec<AuditRow>, DbError> {
        let rows = sqlx::query_as::<_, AuditRow>(
            "SELECT id, actor_name, action, table_name AS entity,
                    row_id AS entity_id, detail,
                    to_char(created_at, 'YYYY-MM-DD HH24:MI:SS') AS created_at
             FROM alr46_adm.audit_log WHERE table_name = $1 AND row_id = $2
             ORDER BY id DESC LIMIT $3",
        )
        .bind(entity)
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn count_employees(&self) -> Result<i64, DbError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM alr46_emp.employees WHERE deleted_at IS NULL")
                .fetch_one(&self.pool)
                .await?;
        Ok(count)
    }

    pub async fn current_year(&self) -> i32 {
        Local::now().year()
    }
}

async fn audit_tx(
    tx: &mut sqlx::PgConnection,
    actor: &Actor,
    action: &str,
    entity: &str,
    entity_id: Option<i64>,
    detail: &str,
) -> Result<(), DbError> {
    let schema = match entity {
        "employee" => "alr46_emp",
        "attendance" | "leave" => "alr46_att",
        "user" | "system" => "alr46_adm",
        _ => "alr46_adm",
    };
    sqlx::query(
        "INSERT INTO alr46_adm.audit_log
         (schema_name, table_name, row_id, action, user_id, actor_name, detail)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(schema)
    .bind(entity)
    .bind(entity_id)
    .bind(action)
    .bind(actor.user_id)
    .bind(&actor.name)
    .bind(detail)
    .execute(&mut *tx)
    .await?;
    Ok(())
}

//! Akses data multi-database PostgreSQL.
//!
//! Satu database per modul:
//! - `*_adm` : user, role, audit
//! - `*_org` : departemen, jabatan
//! - `*_emp` : karyawan
//! - `*_att` : kehadiran
//! - `*_lve` : cuti, saldo, pengajuan
//!
//! Tidak ada join lintas database. Data dari database berbeda dirakit di
//! lapisan ini (bukan di handler/template), sehingga aturan tetap terpusat.

use chrono::{Datelike, Local};
use hris_domain::{LeaveError, LeaveStatus, total_days};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{PgPool, Row};
use std::collections::{HashMap, HashSet};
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
    pub prefix: String,
}

impl Default for DbConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 5432,
            user: "alrust".into(),
            password: "Albil12#".into(),
            prefix: "alrust46".into(),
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
            prefix: std::env::var("HRIS_DB_PREFIX").unwrap_or(default.prefix),
        }
    }

    pub fn database(&self, suffix: &str) -> String {
        format!("{}_{}", self.prefix, suffix)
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
    pub(crate) adm: PgPool,
    pub(crate) org: PgPool,
    pub(crate) emp: PgPool,
    pub(crate) att: PgPool,
    pub(crate) lve: PgPool,
    pub config: DbConfig,
}

fn now_text() -> String {
    Local::now()
        .naive_local()
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

async fn open_pool(config: &DbConfig, suffix: &str) -> Result<PgPool, DbError> {
    let database = config.database(suffix);
    PgPoolOptions::new()
        .max_connections(5)
        .connect_with(config.options(&database))
        .await
        .map_err(|error| {
            DbError::Config(format!(
                "tidak dapat terhubung ke database {database}: {error}"
            ))
        })
}

impl Db {
    pub async fn connect_from_env() -> Result<Self, DbError> {
        Self::connect(DbConfig::from_env()).await
    }

    pub async fn connect(config: DbConfig) -> Result<Self, DbError> {
        let adm = open_pool(&config, "adm").await?;
        let org = open_pool(&config, "org").await?;
        let emp = open_pool(&config, "emp").await?;
        let att = open_pool(&config, "att").await?;
        let lve = open_pool(&config, "lve").await?;

        sqlx::migrate!("./migrations/adm").run(&adm).await?;
        sqlx::migrate!("./migrations/org").run(&org).await?;
        sqlx::migrate!("./migrations/emp").run(&emp).await?;
        sqlx::migrate!("./migrations/att").run(&att).await?;
        sqlx::migrate!("./migrations/lve").run(&lve).await?;

        Ok(Self {
            adm,
            org,
            emp,
            att,
            lve,
            config,
        })
    }

    pub fn database_names(&self) -> Vec<String> {
        ["adm", "org", "emp", "att", "lve"]
            .iter()
            .map(|suffix| self.config.database(suffix))
            .collect()
    }

    pub async fn health(&self) -> Result<(), DbError> {
        for pool in [&self.adm, &self.org, &self.emp, &self.att, &self.lve] {
            sqlx::query("SELECT 1").execute(pool).await?;
        }
        Ok(())
    }

    // ---------- Auth ----------

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM adm_user WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.adm)
        .await?;
        Ok(row)
    }

    pub async fn find_user_by_id(&self, id: i64) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM adm_user WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.adm)
        .await?;
        Ok(row)
    }

    // ---------- Master data ----------

    pub async fn departments(&self) -> Result<Vec<DepartmentRow>, DbError> {
        let rows = sqlx::query_as::<_, DepartmentRow>(
            "SELECT id, code, name FROM tbl_department ORDER BY name",
        )
        .fetch_all(&self.org)
        .await?;
        Ok(rows)
    }

    pub async fn positions(&self) -> Result<Vec<PositionRow>, DbError> {
        let rows = sqlx::query_as::<_, PositionRow>(
            "SELECT id, code, name, department_id FROM tbl_position ORDER BY name",
        )
        .fetch_all(&self.org)
        .await?;
        Ok(rows)
    }

    // ---------- Karyawan ----------

    const EMPLOYEE_SELECT: &'static str = "SELECT id, employee_no, full_name, email, phone,
            department_id, NULL::TEXT AS department_name, position_id,
            NULL::TEXT AS position_name, supervisor_id,
            NULL::TEXT AS supervisor_name, join_date, employment_type, status, is_dummy
        FROM emp_employee";

    pub async fn list_employees(
        &self,
        search: &str,
        department_id: Option<i64>,
        status: &str,
        limit: i64,
    ) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE deleted_at IS NULL
             AND ($1 = '' OR lower(full_name) LIKE '%' || lower($1) || '%'
                  OR lower(employee_no) LIKE '%' || lower($1) || '%'
                  OR lower(email) LIKE '%' || lower($1) || '%')
             AND ($2::BIGINT IS NULL OR department_id = $2)
             AND ($3 = '' OR status = $3)
             ORDER BY employee_no LIMIT $4",
            Self::EMPLOYEE_SELECT
        );
        let mut rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(search)
            .bind(department_id)
            .bind(status)
            .bind(limit)
            .fetch_all(&self.emp)
            .await?;
        self.enrich_employees(&mut rows).await?;
        Ok(rows)
    }

    pub async fn get_employee(&self, id: i64) -> Result<Option<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE id = $1 AND deleted_at IS NULL",
            Self::EMPLOYEE_SELECT
        );
        let row = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(id)
            .fetch_optional(&self.emp)
            .await?;
        let mut rows: Vec<EmployeeRow> = row.into_iter().collect();
        self.enrich_employees(&mut rows).await?;
        Ok(rows.pop())
    }

    pub async fn employee_by_email(&self, email: &str) -> Result<Option<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE lower(email) = lower($1) AND deleted_at IS NULL",
            Self::EMPLOYEE_SELECT
        );
        let row = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(email)
            .fetch_optional(&self.emp)
            .await?;
        let mut rows: Vec<EmployeeRow> = row.into_iter().collect();
        self.enrich_employees(&mut rows).await?;
        Ok(rows.pop())
    }

    pub async fn subordinates(&self, supervisor_id: i64) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE supervisor_id = $1 AND deleted_at IS NULL ORDER BY full_name",
            Self::EMPLOYEE_SELECT
        );
        let mut rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(supervisor_id)
            .fetch_all(&self.emp)
            .await?;
        self.enrich_employees(&mut rows).await?;
        Ok(rows)
    }

    pub async fn create_employee(
        &self,
        input: &NewEmployeeInput,
        actor: &Actor,
    ) -> Result<i64, DbError> {
        let now = now_text();
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO emp_employee
             (employee_no, full_name, email, phone, department_id, position_id,
              supervisor_id, join_date, employment_type, status, is_dummy,
              created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, TRUE, $11, $11)
             RETURNING id",
        )
        .bind(&input.employee_no)
        .bind(&input.full_name)
        .bind(&input.email)
        .bind(&input.phone)
        .bind(input.department_id)
        .bind(input.position_id)
        .bind(input.supervisor_id)
        .bind(&input.join_date)
        .bind(&input.employment_type)
        .bind(&input.status)
        .bind(&now)
        .fetch_one(&self.emp)
        .await?;
        self.audit(
            actor,
            "create",
            "employee",
            Some(id),
            &format!("{} ({})", input.full_name, input.employee_no),
        )
        .await?;
        Ok(id)
    }

    pub async fn update_employee(
        &self,
        id: i64,
        input: &NewEmployeeInput,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let result = sqlx::query(
            "UPDATE emp_employee SET employee_no = $2, full_name = $3, email = $4,
                 phone = $5, department_id = $6, position_id = $7, supervisor_id = $8,
                 join_date = $9, employment_type = $10, status = $11, updated_at = $12
             WHERE id = $1 AND deleted_at IS NULL",
        )
        .bind(id)
        .bind(&input.employee_no)
        .bind(&input.full_name)
        .bind(&input.email)
        .bind(&input.phone)
        .bind(input.department_id)
        .bind(input.position_id)
        .bind(input.supervisor_id)
        .bind(&input.join_date)
        .bind(&input.employment_type)
        .bind(&input.status)
        .bind(now_text())
        .execute(&self.emp)
        .await?;
        if result.rows_affected() == 0 {
            return Err(DbError::NotFound);
        }
        self.audit(
            actor,
            "update",
            "employee",
            Some(id),
            &format!("{} ({})", input.full_name, input.employee_no),
        )
        .await?;
        Ok(())
    }

    pub async fn soft_delete_employee(&self, id: i64, actor: &Actor) -> Result<(), DbError> {
        let name: Option<String> =
            sqlx::query_scalar("SELECT full_name FROM emp_employee WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.emp)
                .await?;
        let Some(name) = name else {
            return Err(DbError::NotFound);
        };
        sqlx::query("UPDATE emp_employee SET deleted_at = $2 WHERE id = $1")
            .bind(id)
            .bind(now_text())
            .execute(&self.emp)
            .await?;
        sqlx::query("UPDATE adm_user SET is_active = FALSE WHERE employee_id = $1")
            .bind(id)
            .execute(&self.adm)
            .await?;
        self.audit(
            actor,
            "delete",
            "employee",
            Some(id),
            &format!("soft delete: {name}"),
        )
        .await?;
        Ok(())
    }

    pub async fn recent_employees(&self, limit: i64) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE deleted_at IS NULL ORDER BY id DESC LIMIT $1",
            Self::EMPLOYEE_SELECT
        );
        let mut rows = sqlx::query_as::<_, EmployeeRow>(&sql)
            .bind(limit)
            .fetch_all(&self.emp)
            .await?;
        self.enrich_employees(&mut rows).await?;
        Ok(rows)
    }

    /// Melengkapi nama departemen/jabatan/atasan dari database org & emp.
    async fn enrich_employees(&self, rows: &mut [EmployeeRow]) -> Result<(), DbError> {
        let department_ids = unique_ids(rows.iter().filter_map(|row| row.department_id));
        if !department_ids.is_empty() {
            let departments: Vec<(i64, String)> =
                sqlx::query_as("SELECT id, name FROM tbl_department WHERE id = ANY($1)")
                    .bind(&department_ids)
                    .fetch_all(&self.org)
                    .await?;
            let map: HashMap<i64, String> = departments.into_iter().collect();
            for row in rows.iter_mut() {
                row.department_name = row.department_id.and_then(|id| map.get(&id).cloned());
            }
        }

        let position_ids = unique_ids(rows.iter().filter_map(|row| row.position_id));
        if !position_ids.is_empty() {
            let positions: Vec<(i64, String)> =
                sqlx::query_as("SELECT id, name FROM tbl_position WHERE id = ANY($1)")
                    .bind(&position_ids)
                    .fetch_all(&self.org)
                    .await?;
            let map: HashMap<i64, String> = positions.into_iter().collect();
            for row in rows.iter_mut() {
                row.position_name = row.position_id.and_then(|id| map.get(&id).cloned());
            }
        }

        let supervisor_ids = unique_ids(rows.iter().filter_map(|row| row.supervisor_id));
        if !supervisor_ids.is_empty() {
            let supervisors: Vec<(i64, String)> =
                sqlx::query_as("SELECT id, full_name FROM emp_employee WHERE id = ANY($1)")
                    .bind(&supervisor_ids)
                    .fetch_all(&self.emp)
                    .await?;
            let map: HashMap<i64, String> = supervisors.into_iter().collect();
            for row in rows.iter_mut() {
                row.supervisor_name = row.supervisor_id.and_then(|id| map.get(&id).cloned());
            }
        }
        Ok(())
    }

    // ---------- Kehadiran ----------

    pub async fn attendance_for(
        &self,
        employee_id: i64,
        work_date: &str,
    ) -> Result<Option<AttendanceRow>, DbError> {
        let row = sqlx::query_as::<_, AttendanceRow>(
            "SELECT id, employee_id, work_date, clock_in, clock_out, status, source
             FROM att_attendance WHERE employee_id = $1 AND work_date = $2",
        )
        .bind(employee_id)
        .bind(work_date)
        .fetch_optional(&self.att)
        .await?;
        Ok(row)
    }

    /// Mengembalikan `false` jika sudah pernah clock-in pada tanggal tersebut.
    pub async fn clock_in(
        &self,
        employee_id: i64,
        work_date: &str,
        time: &str,
        late: bool,
        actor: &Actor,
    ) -> Result<bool, DbError> {
        let status = if late { "late" } else { "present" };
        let result = sqlx::query(
            "INSERT INTO att_attendance
             (employee_id, work_date, clock_in, status, source, created_at)
             VALUES ($1, $2, $3, $4, 'web', $5)
             ON CONFLICT (employee_id, work_date) DO NOTHING",
        )
        .bind(employee_id)
        .bind(work_date)
        .bind(time)
        .bind(status)
        .bind(now_text())
        .execute(&self.att)
        .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        self.audit(
            actor,
            "clock_in",
            "attendance",
            Some(employee_id),
            &format!("{work_date} {time} ({status})"),
        )
        .await?;
        Ok(true)
    }

    pub async fn clock_out(
        &self,
        employee_id: i64,
        work_date: &str,
        time: &str,
        actor: &Actor,
    ) -> Result<bool, DbError> {
        let result = sqlx::query(
            "UPDATE att_attendance SET clock_out = $3
             WHERE employee_id = $1 AND work_date = $2
               AND clock_in IS NOT NULL AND clock_out IS NULL",
        )
        .bind(employee_id)
        .bind(work_date)
        .bind(time)
        .execute(&self.att)
        .await?;
        if result.rows_affected() == 0 {
            return Ok(false);
        }
        self.audit(
            actor,
            "clock_out",
            "attendance",
            Some(employee_id),
            &format!("{work_date} {time}"),
        )
        .await?;
        Ok(true)
    }

    pub async fn attendance_history(
        &self,
        employee_id: i64,
        month_prefix: &str,
    ) -> Result<Vec<AttendanceRow>, DbError> {
        let rows = sqlx::query_as::<_, AttendanceRow>(
            "SELECT id, employee_id, work_date, clock_in, clock_out, status, source
             FROM att_attendance
             WHERE employee_id = $1 AND substr(work_date, 1, 7) = $2
             ORDER BY work_date DESC",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_all(&self.att)
        .await?;
        Ok(rows)
    }

    pub async fn attendance_summary(
        &self,
        employee_id: i64,
        month_prefix: &str,
    ) -> Result<AttendanceSummary, DbError> {
        let (present_days, late_days): (i64, i64) = sqlx::query_as(
            "SELECT
                COUNT(*) FILTER (WHERE clock_in IS NOT NULL) AS present_days,
                COUNT(*) FILTER (WHERE status = 'late') AS late_days
             FROM att_attendance
             WHERE employee_id = $1 AND substr(work_date, 1, 7) = $2",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_one(&self.att)
        .await?;
        let leave_days: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(days), 0)::BIGINT FROM att_leave_request
             WHERE employee_id = $1 AND status = 'approved'
               AND substr(start_date, 1, 7) = $2",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_one(&self.lve)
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
            "SELECT b.leave_type_id, t.code, t.name_id, t.name_en, b.entitled, b.used
             FROM att_leave_balance b
             JOIN att_leave_type t ON t.id = b.leave_type_id
             WHERE b.employee_id = $1 AND b.year = $2
             ORDER BY t.code",
        )
        .bind(employee_id)
        .bind(i64::from(year))
        .fetch_all(&self.lve)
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
        .fetch_all(&self.lve)
        .await?;
        let mut rows = rows;
        self.enrich_leaves(&mut rows).await?;
        Ok(rows)
    }

    const LEAVE_SELECT: &'static str = "SELECT r.id, r.employee_id, ''::TEXT AS employee_name,
            t.code AS leave_code, t.name_id AS leave_name_id, t.name_en AS leave_name_en,
            r.start_date, r.end_date, r.days, r.reason, r.status,
            r.approver_id, NULL::TEXT AS approver_name, r.created_at
        FROM att_leave_request r
        JOIN att_leave_type t ON t.id = r.leave_type_id";

    pub async fn pending_leave_for(
        &self,
        approver_employee_id: i64,
        can_all: bool,
        limit: i64,
    ) -> Result<Vec<LeaveRequestRow>, DbError> {
        let sql = format!(
            "{} WHERE r.status = 'pending' ORDER BY r.created_at ASC LIMIT 500",
            Self::LEAVE_SELECT
        );
        let mut rows = sqlx::query_as::<_, LeaveRequestRow>(&sql)
            .fetch_all(&self.lve)
            .await?;
        self.enrich_leaves(&mut rows).await?;
        if !can_all {
            let ids = unique_ids(rows.iter().map(|row| row.employee_id));
            let supervisors: Vec<(i64, Option<i64>)> =
                sqlx::query_as("SELECT id, supervisor_id FROM emp_employee WHERE id = ANY($1)")
                    .bind(&ids)
                    .fetch_all(&self.emp)
                    .await?;
            let map: HashMap<i64, Option<i64>> = supervisors.into_iter().collect();
            rows.retain(|row| {
                map.get(&row.employee_id).copied().flatten() == Some(approver_employee_id)
            });
        }
        rows.truncate(limit as usize);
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
        let mut tx = self.lve.begin().await?;
        let remaining: Option<i64> = sqlx::query_scalar(
            "SELECT entitled - used FROM att_leave_balance
             WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3",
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
            "INSERT INTO att_leave_request
             (employee_id, leave_type_id, start_date, end_date, days, reason,
              status, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7, $7)
             RETURNING id",
        )
        .bind(employee_id)
        .bind(leave_type_id)
        .bind(start_date)
        .bind(end_date)
        .bind(days)
        .bind(reason)
        .bind(now_text())
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        self.audit(
            actor,
            "leave_request",
            "leave",
            Some(id),
            &format!("{start_date}..{end_date} ({days} hari)"),
        )
        .await?;
        Ok(id)
    }

    /// Pemilik pengajuan + atasan, untuk pemeriksaan data scope.
    pub async fn leave_owner(&self, request_id: i64) -> Result<Option<LeaveOwner>, DbError> {
        let row = sqlx::query_as::<_, (i64, String)>(
            "SELECT employee_id, status FROM att_leave_request WHERE id = $1",
        )
        .bind(request_id)
        .fetch_optional(&self.lve)
        .await?;
        let Some((employee_id, status)) = row else {
            return Ok(None);
        };
        let supervisor_id: Option<i64> =
            sqlx::query_scalar("SELECT supervisor_id FROM emp_employee WHERE id = $1")
                .bind(employee_id)
                .fetch_one(&self.emp)
                .await?;
        Ok(Some(LeaveOwner {
            employee_id,
            supervisor_id,
            status,
        }))
    }

    /// Menyetujui atau menolak pengajuan. Saat disetujui, saldo dipotong.
    pub async fn decide_leave(
        &self,
        request_id: i64,
        approver_employee_id: Option<i64>,
        approve: bool,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let mut tx = self.lve.begin().await?;
        let row = sqlx::query(
            "SELECT employee_id, leave_type_id, days, status, start_date
             FROM att_leave_request WHERE id = $1",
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
            "UPDATE att_leave_request
             SET status = $2, approver_id = $3, decided_at = $4, updated_at = $4
             WHERE id = $1",
        )
        .bind(request_id)
        .bind(new_status)
        .bind(approver_employee_id)
        .bind(now_text())
        .execute(&mut *tx)
        .await?;
        if approve {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let result = sqlx::query(
                "UPDATE att_leave_balance SET used = used + $4
                 WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3
                   AND entitled - used >= $4",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(i64::from(year))
            .bind(days)
            .execute(&mut *tx)
            .await?;
            if result.rows_affected() == 0 {
                return Err(DbError::InsufficientBalance);
            }
        }
        tx.commit().await?;
        self.audit(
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
        Ok(())
    }

    pub async fn cancel_leave(
        &self,
        request_id: i64,
        employee_id: i64,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let mut tx = self.lve.begin().await?;
        let row = sqlx::query(
            "SELECT leave_type_id, days, status, start_date FROM att_leave_request
             WHERE id = $1 AND employee_id = $2",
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
            "UPDATE att_leave_request SET status = 'cancelled', updated_at = $2
             WHERE id = $1",
        )
        .bind(request_id)
        .bind(now_text())
        .execute(&mut *tx)
        .await?;
        if current == LeaveStatus::Approved {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            sqlx::query(
                "UPDATE att_leave_balance SET used = GREATEST(0, used - $4)
                 WHERE employee_id = $1 AND leave_type_id = $2 AND year = $3",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(i64::from(year))
            .bind(days)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        self.audit(
            actor,
            "leave_cancel",
            "leave",
            Some(request_id),
            &format!("dibatalkan oleh {}", actor.name),
        )
        .await?;
        Ok(())
    }

    // ---------- Dasbor & audit ----------

    pub async fn dashboard_counts(&self, today: &str) -> Result<DashboardCounts, DbError> {
        let employees: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM emp_employee
             WHERE deleted_at IS NULL AND status = 'active'",
        )
        .fetch_one(&self.emp)
        .await?;
        let present_today: i64 = sqlx::query_scalar(
            "SELECT COUNT(DISTINCT employee_id) FROM att_attendance
             WHERE work_date = $1 AND clock_in IS NOT NULL",
        )
        .bind(today)
        .fetch_one(&self.att)
        .await?;
        let pending_leave: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM att_leave_request WHERE status = 'pending'")
                .fetch_one(&self.lve)
                .await?;
        Ok(DashboardCounts {
            employees,
            present_today,
            pending_leave,
            active_contracts: employees,
        })
    }

    pub async fn audit(
        &self,
        actor: &Actor,
        action: &str,
        entity: &str,
        entity_id: Option<i64>,
        detail: &str,
    ) -> Result<(), DbError> {
        let mut tx = self.adm.begin().await?;
        audit_tx(&mut tx, actor, action, entity, entity_id, detail).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn recent_audit(&self, limit: i64) -> Result<Vec<AuditRow>, DbError> {
        let rows = sqlx::query_as::<_, AuditRow>(
            "SELECT id, actor_name, action, entity, entity_id, detail, created_at
             FROM adm_audit_log ORDER BY id DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.adm)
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
            "SELECT id, actor_name, action, entity, entity_id, detail, created_at
             FROM adm_audit_log WHERE entity = $1 AND entity_id = $2
             ORDER BY id DESC LIMIT $3",
        )
        .bind(entity)
        .bind(entity_id)
        .bind(limit)
        .fetch_all(&self.adm)
        .await?;
        Ok(rows)
    }

    pub async fn count_employees(&self) -> Result<i64, DbError> {
        let count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM emp_employee WHERE deleted_at IS NULL")
                .fetch_one(&self.emp)
                .await?;
        Ok(count)
    }

    pub async fn current_year(&self) -> i32 {
        Local::now().year()
    }

    async fn enrich_leaves(&self, rows: &mut [LeaveRequestRow]) -> Result<(), DbError> {
        let ids = unique_ids(
            rows.iter()
                .flat_map(|row| [Some(row.employee_id), row.approver_id])
                .flatten(),
        );
        if ids.is_empty() {
            return Ok(());
        }
        let people: Vec<(i64, String)> =
            sqlx::query_as("SELECT id, full_name FROM emp_employee WHERE id = ANY($1)")
                .bind(&ids)
                .fetch_all(&self.emp)
                .await?;
        let map: HashMap<i64, String> = people.into_iter().collect();
        for row in rows.iter_mut() {
            row.employee_name = map
                .get(&row.employee_id)
                .cloned()
                .unwrap_or_else(|| format!("#{}", row.employee_id));
            row.approver_name = row.approver_id.and_then(|id| map.get(&id).cloned());
        }
        Ok(())
    }
}

fn unique_ids(values: impl Iterator<Item = i64>) -> Vec<i64> {
    values.collect::<HashSet<_>>().into_iter().collect()
}

async fn audit_tx(
    tx: &mut sqlx::PgConnection,
    actor: &Actor,
    action: &str,
    entity: &str,
    entity_id: Option<i64>,
    detail: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO adm_audit_log
         (actor_user_id, actor_name, action, entity, entity_id, detail, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(actor.user_id)
    .bind(&actor.name)
    .bind(action)
    .bind(entity)
    .bind(entity_id)
    .bind(detail)
    .bind(now_text())
    .execute(&mut *tx)
    .await?;
    Ok(())
}

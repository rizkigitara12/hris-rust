//! Akses data. Semua SQL berada di crate ini dan selalu memakai parameter
//! terikat (tidak ada string SQL yang dirakit dari input pengguna).

use chrono::{Datelike, Local};
use hris_domain::{LeaveError, LeaveStatus, total_days};
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;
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
    #[error("seed gagal: {0}")]
    Seed(String),
}

impl From<LeaveError> for DbError {
    fn from(_: LeaveError) -> Self {
        Self::InvalidState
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
    pool: SqlitePool,
}

fn now_text() -> String {
    Local::now()
        .naive_local()
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

impl Db {
    pub async fn connect(url: &str) -> Result<Self, DbError> {
        let options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            .foreign_keys(true)
            .journal_mode(SqliteJournalMode::Wal);
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    pub async fn health(&self) -> Result<(), DbError> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    // ---------- Auth ----------

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM adm_user WHERE email = ?1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    pub async fn find_user_by_id(&self, id: i64) -> Result<Option<UserRow>, DbError> {
        let row = sqlx::query_as::<_, UserRow>(
            "SELECT id, email, password_hash, role, full_name, employee_id, is_active
             FROM adm_user WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    // ---------- Master data ----------

    pub async fn departments(&self) -> Result<Vec<DepartmentRow>, DbError> {
        let rows = sqlx::query_as::<_, DepartmentRow>(
            "SELECT id, code, name FROM tbl_department ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn positions(&self) -> Result<Vec<PositionRow>, DbError> {
        let rows = sqlx::query_as::<_, PositionRow>(
            "SELECT id, code, name, department_id FROM tbl_position ORDER BY name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    // ---------- Karyawan ----------

    const EMPLOYEE_SELECT: &'static str = "SELECT e.id, e.employee_no, e.full_name, e.email,
            e.phone, e.department_id, d.name AS department_name, e.position_id,
            p.name AS position_name, e.supervisor_id, s.full_name AS supervisor_name,
            e.join_date, e.employment_type, e.status, e.is_dummy
        FROM emp_employee e
        LEFT JOIN tbl_department d ON d.id = e.department_id
        LEFT JOIN tbl_position p ON p.id = e.position_id
        LEFT JOIN emp_employee s ON s.id = e.supervisor_id";

    pub async fn list_employees(
        &self,
        search: &str,
        department_id: Option<i64>,
        status: &str,
        limit: i64,
    ) -> Result<Vec<EmployeeRow>, DbError> {
        let sql = format!(
            "{} WHERE e.deleted_at IS NULL
             AND (?1 = '' OR lower(e.full_name) LIKE '%' || lower(?1) || '%'
                  OR lower(e.employee_no) LIKE '%' || lower(?1) || '%'
                  OR lower(e.email) LIKE '%' || lower(?1) || '%')
             AND (?2 IS NULL OR e.department_id = ?2)
             AND (?3 = '' OR e.status = ?3)
             ORDER BY e.employee_no LIMIT ?4",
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
            "{} WHERE e.id = ?1 AND e.deleted_at IS NULL",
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
            "{} WHERE lower(e.email) = lower(?1) AND e.deleted_at IS NULL",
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
            "{} WHERE e.supervisor_id = ?1 AND e.deleted_at IS NULL ORDER BY e.full_name",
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "INSERT INTO emp_employee
             (employee_no, full_name, email, phone, department_id, position_id,
              supervisor_id, join_date, employment_type, status, is_dummy,
              created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, ?11, ?11)",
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
        .execute(&mut *tx)
        .await?;
        let id = result.last_insert_rowid();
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "UPDATE emp_employee SET employee_no = ?2, full_name = ?3, email = ?4,
                 phone = ?5, department_id = ?6, position_id = ?7, supervisor_id = ?8,
                 join_date = ?9, employment_type = ?10, status = ?11, updated_at = ?12
             WHERE id = ?1 AND deleted_at IS NULL",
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
        .bind(&now)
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let name: Option<String> =
            sqlx::query_scalar("SELECT full_name FROM emp_employee WHERE id = ?1")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        let Some(name) = name else {
            return Err(DbError::NotFound);
        };
        sqlx::query("UPDATE emp_employee SET deleted_at = ?2, is_dummy = 1 WHERE id = ?1")
            .bind(id)
            .bind(&now)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE adm_user SET is_active = 0 WHERE employee_id = ?1")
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
            "{} WHERE e.deleted_at IS NULL ORDER BY e.id DESC LIMIT ?1",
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
            "SELECT id, employee_id, work_date, clock_in, clock_out, status, source
             FROM att_attendance WHERE employee_id = ?1 AND work_date = ?2",
        )
        .bind(employee_id)
        .bind(work_date)
        .fetch_optional(&self.pool)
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let result = sqlx::query(
            "INSERT INTO att_attendance
             (employee_id, work_date, clock_in, status, source, created_at)
             VALUES (?1, ?2, ?3, ?4, 'web', ?5)
             ON CONFLICT (employee_id, work_date) DO NOTHING",
        )
        .bind(employee_id)
        .bind(work_date)
        .bind(time)
        .bind(status)
        .bind(&now)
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
            "UPDATE att_attendance SET clock_out = ?3
             WHERE employee_id = ?1 AND work_date = ?2
               AND clock_in IS NOT NULL AND clock_out IS NULL",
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
            "SELECT id, employee_id, work_date, clock_in, clock_out, status, source
             FROM att_attendance
             WHERE employee_id = ?1 AND substr(work_date, 1, 7) = ?2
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
        let row = sqlx::query_as::<_, AttendanceSummary>(
            "SELECT
                (SELECT COUNT(*) FROM att_attendance
                  WHERE employee_id = ?1 AND substr(work_date, 1, 7) = ?2
                    AND clock_in IS NOT NULL) AS present_days,
                (SELECT COUNT(*) FROM att_attendance
                  WHERE employee_id = ?1 AND substr(work_date, 1, 7) = ?2
                    AND status = 'late') AS late_days,
                (SELECT COALESCE(SUM(days), 0) FROM att_leave_request
                  WHERE employee_id = ?1 AND status = 'approved'
                    AND substr(start_date, 1, 7) = ?2) AS leave_days",
        )
        .bind(employee_id)
        .bind(month_prefix)
        .fetch_one(&self.pool)
        .await?;
        Ok(row)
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
             WHERE b.employee_id = ?1 AND b.year = ?2
             ORDER BY t.code",
        )
        .bind(employee_id)
        .bind(year)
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
            "{} WHERE r.employee_id = ?1 AND (?2 = '' OR r.status = ?2)
                 ORDER BY r.start_date DESC LIMIT ?3",
            Self::LEAVE_SELECT
        ))
        .bind(employee_id)
        .bind(status)
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    const LEAVE_SELECT: &'static str = "SELECT r.id, r.employee_id, e.full_name AS employee_name,
            t.code AS leave_code, t.name_id AS leave_name_id, t.name_en AS leave_name_en,
            r.start_date, r.end_date, r.days, r.reason, r.status,
            a.full_name AS approver_name, r.created_at
        FROM att_leave_request r
        JOIN emp_employee e ON e.id = r.employee_id
        JOIN att_leave_type t ON t.id = r.leave_type_id
        LEFT JOIN emp_employee a ON a.id = r.approver_id";

    pub async fn pending_leave_for(
        &self,
        approver_employee_id: i64,
        can_all: bool,
        limit: i64,
    ) -> Result<Vec<LeaveRequestRow>, DbError> {
        let sql = format!(
            "{} WHERE r.status = 'pending'
             AND (?1 = 1 OR e.supervisor_id = ?2)
             ORDER BY r.created_at ASC LIMIT ?3",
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let balance = sqlx::query(
            "SELECT entitled - used AS remaining FROM att_leave_balance
             WHERE employee_id = ?1 AND leave_type_id = ?2 AND year = ?3",
        )
        .bind(employee_id)
        .bind(leave_type_id)
        .bind(year)
        .fetch_optional(&mut *tx)
        .await?;
        let remaining: i64 = balance
            .as_ref()
            .map(|row| row.get::<i64, _>("remaining"))
            .unwrap_or(0);
        if days > remaining {
            return Err(DbError::InsufficientBalance);
        }
        let result = sqlx::query(
            "INSERT INTO att_leave_request
             (employee_id, leave_type_id, start_date, end_date, days, reason,
              status, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'pending', ?7, ?7)",
        )
        .bind(employee_id)
        .bind(leave_type_id)
        .bind(start_date)
        .bind(end_date)
        .bind(days)
        .bind(reason)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        let id = result.last_insert_rowid();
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

    /// Pemilik pengajuan + atasan, untuk pemeriksaan data scope.
    pub async fn leave_owner(&self, request_id: i64) -> Result<Option<LeaveOwner>, DbError> {
        let row = sqlx::query_as::<_, LeaveOwner>(
            "SELECT r.employee_id, e.supervisor_id, r.status
             FROM att_leave_request r
             JOIN emp_employee e ON e.id = r.employee_id
             WHERE r.id = ?1",
        )
        .bind(request_id)
        .fetch_optional(&self.pool)
        .await?;
        Ok(row)
    }

    /// Menyetujui atau menolak pengajuan. Saat disetujui, saldo dipotong.
    pub async fn decide_leave(
        &self,
        request_id: i64,
        approver_employee_id: Option<i64>,
        approve: bool,
        actor: &Actor,
    ) -> Result<(), DbError> {
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            "SELECT employee_id, leave_type_id, days, status, start_date
             FROM att_leave_request WHERE id = ?1",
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
             SET status = ?2, approver_id = ?3, decided_at = ?4, updated_at = ?4
             WHERE id = ?1",
        )
        .bind(request_id)
        .bind(new_status)
        .bind(approver_employee_id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        if approve {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            let result = sqlx::query(
                "UPDATE att_leave_balance SET used = used + ?4
                 WHERE employee_id = ?1 AND leave_type_id = ?2 AND year = ?3
                   AND entitled - used >= ?4",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(year)
            .bind(days)
            .execute(&mut *tx)
            .await?;
            if result.rows_affected() == 0 {
                return Err(DbError::InsufficientBalance);
            }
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
        let now = now_text();
        let mut tx = self.pool.begin().await?;
        let row = sqlx::query(
            "SELECT leave_type_id, days, status, start_date FROM att_leave_request
             WHERE id = ?1 AND employee_id = ?2",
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
            "UPDATE att_leave_request SET status = 'cancelled', updated_at = ?2
             WHERE id = ?1",
        )
        .bind(request_id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
        if current == LeaveStatus::Approved {
            let year: i32 = start_date
                .get(0..4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0);
            sqlx::query(
                "UPDATE att_leave_balance SET used = MAX(0, used - ?4)
                 WHERE employee_id = ?1 AND leave_type_id = ?2 AND year = ?3",
            )
            .bind(employee_id)
            .bind(leave_type_id)
            .bind(year)
            .bind(days)
            .execute(&mut *tx)
            .await?;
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
                (SELECT COUNT(*) FROM emp_employee
                  WHERE deleted_at IS NULL AND status = 'active') AS employees,
                (SELECT COUNT(DISTINCT employee_id) FROM att_attendance
                  WHERE work_date = ?1 AND clock_in IS NOT NULL) AS present_today,
                (SELECT COUNT(*) FROM att_leave_request WHERE status = 'pending') AS pending_leave,
                (SELECT COUNT(*) FROM emp_employee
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
            "SELECT id, actor_name, action, entity, entity_id, detail, created_at
             FROM adm_audit_log ORDER BY id DESC LIMIT ?1",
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
            "SELECT id, actor_name, action, entity, entity_id, detail, created_at
             FROM adm_audit_log WHERE entity = ?1 AND entity_id = ?2
             ORDER BY id DESC LIMIT ?3",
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
            sqlx::query_scalar("SELECT COUNT(*) FROM emp_employee WHERE deleted_at IS NULL")
                .fetch_one(&self.pool)
                .await?;
        Ok(count)
    }

    pub async fn current_year(&self) -> i32 {
        Local::now().year()
    }
}

async fn audit_tx(
    tx: &mut sqlx::SqliteConnection,
    actor: &Actor,
    action: &str,
    entity: &str,
    entity_id: Option<i64>,
    detail: &str,
) -> Result<(), DbError> {
    sqlx::query(
        "INSERT INTO adm_audit_log
         (actor_user_id, actor_name, action, entity, entity_id, detail, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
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

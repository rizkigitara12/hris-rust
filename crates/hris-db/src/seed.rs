//! Seed data demo lintas database PostgreSQL (adm/org/emp/att/lve).
//! Tiga karyawan: Frontend Developer, Programmer, QA/Tester.

use crate::{Db, DbError};
use argon2::Argon2;
use argon2::password_hash::{PasswordHasher, SaltString};
use chrono::{Datelike, Duration, Local, NaiveDate, Weekday};
use hris_domain::total_days;
use rand::rngs::OsRng;

pub const DEMO_PASSWORD: &str = "Dummy#2026";

#[derive(Debug, Default)]
pub struct SeedReport {
    pub inserted: bool,
    pub employees: usize,
    pub users: usize,
}

fn hash_password(password: &str) -> Result<String, DbError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| DbError::Seed(err.to_string()))
}

fn next_monday(today: NaiveDate) -> NaiveDate {
    let mut cursor = today;
    while cursor.weekday() != Weekday::Mon {
        cursor += Duration::days(1);
    }
    cursor
}

fn weekday_before(today: NaiveDate, days: i64) -> NaiveDate {
    let mut cursor = today;
    let mut remaining = days;
    while remaining > 0 {
        cursor -= Duration::days(1);
        if !matches!(cursor.weekday(), Weekday::Sat | Weekday::Sun) {
            remaining -= 1;
        }
    }
    cursor
}

pub async fn seed(db: &Db) -> Result<SeedReport, DbError> {
    let existing: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM emp_employee WHERE deleted_at IS NULL")
            .fetch_one(&db.emp)
            .await?;
    if existing > 0 {
        return Ok(SeedReport {
            inserted: false,
            employees: existing as usize,
            users: 0,
        });
    }

    let today = Local::now().date_naive();
    let year = today.year();
    let now = Local::now()
        .naive_local()
        .format("%Y-%m-%d %H:%M:%S")
        .to_string();
    let admin_hash = hash_password(DEMO_PASSWORD)?;
    let rizky_hash = hash_password(DEMO_PASSWORD)?;
    let bagas_hash = hash_password(DEMO_PASSWORD)?;
    let siti_hash = hash_password(DEMO_PASSWORD)?;

    // ---------- ORG ----------
    let mut tx = db.org.begin().await?;
    let mut department_ids = std::collections::HashMap::new();
    for (code, name) in [
        ("TI", "Teknologi Informasi"),
        ("HRD", "Sumber Daya Manusia"),
        ("FIN", "Keuangan"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO tbl_department (code, name) VALUES ($1, $2) RETURNING id",
        )
        .bind(code)
        .bind(name)
        .fetch_one(&mut *tx)
        .await?;
        department_ids.insert(code.to_string(), id);
    }
    let ti_id = department_ids["TI"];
    let hrd_id = department_ids["HRD"];
    let mut position_ids = std::collections::HashMap::new();
    for (code, name, dept) in [
        ("FE", "Frontend Developer", ti_id),
        ("BE", "Programmer", ti_id),
        ("QA", "QA Engineer", ti_id),
        ("HRM", "HR Manager", hrd_id),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO tbl_position (code, name, department_id) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(code)
        .bind(name)
        .bind(dept)
        .fetch_one(&mut *tx)
        .await?;
        position_ids.insert(code.to_string(), id);
    }
    tx.commit().await?;
    let fe_id = position_ids["FE"];
    let be_id = position_ids["BE"];
    let qa_id = position_ids["QA"];

    // ---------- EMP ----------
    let mut tx = db.emp.begin().await?;
    let employees = [
        (
            "EMP-0001",
            "Rizky Aditya",
            "rizky@alfahris.local",
            "+62 812 1111 0001",
            fe_id,
            "permanent",
            "2024-03-04",
        ),
        (
            "EMP-0003",
            "Siti Rahma",
            "siti@alfahris.local",
            "+62 812 1111 0003",
            qa_id,
            "contract",
            "2025-01-06",
        ),
        (
            "EMP-0002",
            "Bagas Pratama",
            "bagas@alfahris.local",
            "+62 812 1111 0002",
            be_id,
            "permanent",
            "2023-08-14",
        ),
    ];
    let mut employee_ids = std::collections::HashMap::new();
    for (no, name, email, phone, position_id, employment_type, join_date) in employees {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO emp_employee
             (employee_no, full_name, email, phone, department_id, position_id,
              join_date, employment_type, status, is_dummy, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'active', TRUE, $9, $9)
             RETURNING id",
        )
        .bind(no)
        .bind(name)
        .bind(email)
        .bind(phone)
        .bind(ti_id)
        .bind(position_id)
        .bind(join_date)
        .bind(employment_type)
        .bind(&now)
        .fetch_one(&mut *tx)
        .await?;
        employee_ids.insert(no.to_string(), id);
    }
    let rizky_id = employee_ids["EMP-0001"];
    let bagas_id = employee_ids["EMP-0002"];
    let siti_id = employee_ids["EMP-0003"];

    for employee_id in [rizky_id, siti_id] {
        sqlx::query("UPDATE emp_employee SET supervisor_id = $2 WHERE id = $1")
            .bind(employee_id)
            .bind(bagas_id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;

    // ---------- ADM ----------
    let mut tx = db.adm.begin().await?;
    for (email, hash, role, full_name, employee_id) in [
        (
            "admin@alfahris.local",
            &admin_hash,
            "hr_admin",
            "Dewi Lestari",
            None,
        ),
        (
            "rizky@alfahris.local",
            &rizky_hash,
            "employee",
            "Rizky Aditya",
            Some(rizky_id),
        ),
        (
            "bagas@alfahris.local",
            &bagas_hash,
            "manager",
            "Bagas Pratama",
            Some(bagas_id),
        ),
        (
            "siti@alfahris.local",
            &siti_hash,
            "employee",
            "Siti Rahma",
            Some(siti_id),
        ),
    ] {
        sqlx::query(
            "INSERT INTO adm_user
             (email, password_hash, role, full_name, employee_id, is_active, created_at)
             VALUES ($1, $2, $3, $4, $5, TRUE, $6)",
        )
        .bind(email)
        .bind(hash)
        .bind(role)
        .bind(full_name)
        .bind(employee_id)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    for (employee_id, name, role) in [
        (rizky_id, "Rizky Aditya", "Frontend Developer"),
        (bagas_id, "Bagas Pratama", "Programmer"),
        (siti_id, "Siti Rahma", "QA Engineer"),
    ] {
        sqlx::query(
            "INSERT INTO adm_audit_log
             (actor_user_id, actor_name, action, entity, entity_id, detail, created_at)
             VALUES (NULL, 'System Seed', 'create', 'employee', $1, $2, $3)",
        )
        .bind(employee_id)
        .bind(format!("Seed karyawan: {name} ({role})"))
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    for (action, entity, detail) in [
        (
            "seed",
            "system",
            "Seed 3 karyawan demo: Frontend, Programmer, QA",
        ),
        (
            "login",
            "user",
            "Akun demo dibuat dengan password Dummy#2026",
        ),
        (
            "config",
            "leave",
            "Saldo cuti tahunan 12 hari untuk tahun berjalan",
        ),
    ] {
        sqlx::query(
            "INSERT INTO adm_audit_log
             (actor_user_id, actor_name, action, entity, entity_id, detail, created_at)
             VALUES (NULL, 'System Seed', $1, $2, NULL, $3, $4)",
        )
        .bind(action)
        .bind(entity)
        .bind(detail)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    // ---------- LVE ----------
    let mut tx = db.lve.begin().await?;
    let ct_id: i64 = sqlx::query_scalar(
        "INSERT INTO att_leave_type (code, name_id, name_en, annual_quota)
         VALUES ('CT', 'Cuti Tahunan', 'Annual Leave', 12) RETURNING id",
    )
    .fetch_one(&mut *tx)
    .await?;
    let iz_id: i64 = sqlx::query_scalar(
        "INSERT INTO att_leave_type (code, name_id, name_en, annual_quota)
         VALUES ('IZ', 'Izin Pribadi', 'Personal Leave', 3) RETURNING id",
    )
    .fetch_one(&mut *tx)
    .await?;

    for (employee_id, type_id, entitled, used) in [
        (rizky_id, ct_id, 12, 0),
        (rizky_id, iz_id, 3, 0),
        (bagas_id, ct_id, 12, 2),
        (bagas_id, iz_id, 3, 0),
        (siti_id, ct_id, 12, 1),
        (siti_id, iz_id, 3, 0),
    ] {
        sqlx::query(
            "INSERT INTO att_leave_balance (employee_id, leave_type_id, year, entitled, used)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(employee_id)
        .bind(type_id)
        .bind(year)
        .bind(entitled)
        .bind(used)
        .execute(&mut *tx)
        .await?;
    }

    let pending_start = next_monday(today) + Duration::days(7);
    let pending_end = pending_start + Duration::days(1);
    let pending_days = total_days(pending_start, pending_end).unwrap_or(1);
    sqlx::query(
        "INSERT INTO att_leave_request
         (employee_id, leave_type_id, start_date, end_date, days, reason, status, created_at, updated_at)
         VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7, $7)",
    )
    .bind(rizky_id)
    .bind(ct_id)
    .bind(pending_start.format("%Y-%m-%d").to_string())
    .bind(pending_end.format("%Y-%m-%d").to_string())
    .bind(pending_days)
    .bind("Acara keluarga di luar kota")
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    for (employee_id, offset, span, reason) in [
        (siti_id, 14i64, 2i64, "Kontrol kesehatan rutin"),
        (bagas_id, 21i64, 1i64, "Menghadiri wisuda keluarga"),
    ] {
        let start = next_monday(today) + Duration::days(offset);
        let end = start + Duration::days(span - 1);
        let days = total_days(start, end).unwrap_or(1);
        sqlx::query(
            "INSERT INTO att_leave_request
             (employee_id, leave_type_id, start_date, end_date, days, reason, status, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7, $7)",
        )
        .bind(employee_id)
        .bind(ct_id)
        .bind(start.format("%Y-%m-%d").to_string())
        .bind(end.format("%Y-%m-%d").to_string())
        .bind(days)
        .bind(reason)
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }

    let approved_day = weekday_before(today, 31);
    sqlx::query(
        "INSERT INTO att_leave_request
         (employee_id, leave_type_id, start_date, end_date, days, reason, status,
          approver_id, decided_at, created_at, updated_at)
         VALUES ($1, $2, $3, $3, 1, $4, 'approved', $5, $6, $6, $6)",
    )
    .bind(siti_id)
    .bind(iz_id)
    .bind(approved_day.format("%Y-%m-%d").to_string())
    .bind("Urusan administrasi pribadi")
    .bind(bagas_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;

    let rejected_day = weekday_before(today, 11);
    sqlx::query(
        "INSERT INTO att_leave_request
         (employee_id, leave_type_id, start_date, end_date, days, reason, status,
          approver_id, decided_at, created_at, updated_at)
         VALUES ($1, $2, $3, $3, 1, $4, 'rejected', $5, $6, $6, $6)",
    )
    .bind(bagas_id)
    .bind(ct_id)
    .bind(rejected_day.format("%Y-%m-%d").to_string())
    .bind("Keperluan yang bentrok dengan rilis")
    .bind(bagas_id)
    .bind(&now)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    // ---------- ATT ----------
    let mut tx = db.att.begin().await?;
    for (employee_id, time_in, time_out, late) in [
        (bagas_id, "08:02", Some("17:05"), false),
        (siti_id, "08:17", None, true),
    ] {
        sqlx::query(
            "INSERT INTO att_attendance
             (employee_id, work_date, clock_in, clock_out, status, source, created_at)
             VALUES ($1, $2, $3, $4, $5, 'seed', $6)",
        )
        .bind(employee_id)
        .bind(today.format("%Y-%m-%d").to_string())
        .bind(time_in)
        .bind(time_out)
        .bind(if late { "late" } else { "present" })
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    for offset in 1..=3i64 {
        let day = weekday_before(today, offset);
        sqlx::query(
            "INSERT INTO att_attendance
             (employee_id, work_date, clock_in, clock_out, status, source, created_at)
             VALUES ($1, $2, '07:58', '17:10', 'present', 'seed', $3)",
        )
        .bind(rizky_id)
        .bind(day.format("%Y-%m-%d").to_string())
        .bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;

    Ok(SeedReport {
        inserted: true,
        employees: 3,
        users: 4,
    })
}

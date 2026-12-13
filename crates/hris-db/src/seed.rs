//! Seed data demo ke database `alr46_hris` (schema alr46_*).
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
        sqlx::query_scalar("SELECT COUNT(*) FROM alr46_emp.employees WHERE deleted_at IS NULL")
            .fetch_one(&db.pool)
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
    let admin_hash = hash_password(DEMO_PASSWORD)?;
    let rizky_hash = hash_password(DEMO_PASSWORD)?;
    let bagas_hash = hash_password(DEMO_PASSWORD)?;
    let siti_hash = hash_password(DEMO_PASSWORD)?;

    let mut tx = db.pool.begin().await?;

    let mut departments = std::collections::HashMap::new();
    for (code, name) in [
        ("TI", "Teknologi Informasi"),
        ("HRD", "Sumber Daya Manusia"),
        ("FIN", "Keuangan"),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO alr46_org.departments (code, name_id, name_en)
             VALUES ($1, $2, $2) RETURNING id",
        )
        .bind(code)
        .bind(name)
        .fetch_one(&mut *tx)
        .await?;
        departments.insert(code.to_string(), id);
    }
    let ti_id = departments["TI"];
    let hrd_id = departments["HRD"];

    let mut positions = std::collections::HashMap::new();
    for (code, title, dept) in [
        ("FE", "Frontend Developer", ti_id),
        ("BE", "Programmer", ti_id),
        ("QA", "QA Engineer", ti_id),
        ("HRM", "HR Manager", hrd_id),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO alr46_org.positions (code, title_id, title_en, department_id)
             VALUES ($1, $2, $2, $3) RETURNING id",
        )
        .bind(code)
        .bind(title)
        .bind(dept)
        .fetch_one(&mut *tx)
        .await?;
        positions.insert(code.to_string(), id);
    }

    let mut employees = std::collections::HashMap::new();
    for (empid, first, last, email, phone, position, employment_type, join_date) in [
        (
            "EMP-0001",
            "Rizky",
            "Aditya",
            "rizky@alfahris.local",
            "+62 812 1111 0001",
            positions["FE"],
            "permanent",
            "2024-03-04",
        ),
        (
            "EMP-0003",
            "Siti",
            "Rahma",
            "siti@alfahris.local",
            "+62 812 1111 0003",
            positions["QA"],
            "contract",
            "2025-01-06",
        ),
        (
            "EMP-0002",
            "Bagas",
            "Pratama",
            "bagas@alfahris.local",
            "+62 812 1111 0002",
            positions["BE"],
            "permanent",
            "2023-08-14",
        ),
    ] {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO alr46_emp.employees
             (empid, first_name, last_name, email, phone, department_id, position_id,
              join_date, employment_type, status, is_dummy)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8::date, $9, 'active', TRUE)
             RETURNING id",
        )
        .bind(empid)
        .bind(first)
        .bind(last)
        .bind(email)
        .bind(phone)
        .bind(ti_id)
        .bind(position)
        .bind(join_date)
        .bind(employment_type)
        .fetch_one(&mut *tx)
        .await?;
        employees.insert(empid.to_string(), id);
    }
    let rizky_id = employees["EMP-0001"];
    let bagas_id = employees["EMP-0002"];
    let siti_id = employees["EMP-0003"];
    for id in [rizky_id, siti_id] {
        sqlx::query("UPDATE alr46_emp.employees SET supervisor_id = $2 WHERE id = $1")
            .bind(id)
            .bind(bagas_id)
            .execute(&mut *tx)
            .await?;
    }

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
            "INSERT INTO alr46_adm.users
             (email, password_hash, role, full_name, employee_id, is_active)
             VALUES ($1, $2, $3, $4, $5, TRUE)",
        )
        .bind(email)
        .bind(hash)
        .bind(role)
        .bind(full_name)
        .bind(employee_id)
        .execute(&mut *tx)
        .await?;
    }

    let ct_id: i64 = sqlx::query_scalar(
        "INSERT INTO alr46_tbl.leave_types (code, name_id, name_en, annual_quota)
         VALUES ('CT', 'Cuti Tahunan', 'Annual Leave', 12) RETURNING id",
    )
    .fetch_one(&mut *tx)
    .await?;
    let iz_id: i64 = sqlx::query_scalar(
        "INSERT INTO alr46_tbl.leave_types (code, name_id, name_en, annual_quota)
         VALUES ('IZ', 'Izin Pribadi', 'Personal Leave', 3) RETURNING id",
    )
    .fetch_one(&mut *tx)
    .await?;

    for (employee_id, empid, type_id, entitled, used) in [
        (rizky_id, "EMP-0001", ct_id, 12, 0),
        (rizky_id, "EMP-0001", iz_id, 3, 0),
        (bagas_id, "EMP-0002", ct_id, 12, 2),
        (bagas_id, "EMP-0002", iz_id, 3, 0),
        (siti_id, "EMP-0003", ct_id, 12, 1),
        (siti_id, "EMP-0003", iz_id, 3, 0),
    ] {
        sqlx::query(
            "INSERT INTO alr46_att.leave_balances
             (employee_id, empid, leave_type_id, year, entitlement, used)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(employee_id)
        .bind(empid)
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
        "INSERT INTO alr46_att.leave_requests
         (employee_id, empid, leave_type_id, start_date, end_date, days, reason, status)
         VALUES ($1, 'EMP-0001', $2, $3::date, $4::date, $5, $6, 'pending')",
    )
    .bind(rizky_id)
    .bind(ct_id)
    .bind(pending_start.format("%Y-%m-%d").to_string())
    .bind(pending_end.format("%Y-%m-%d").to_string())
    .bind(pending_days)
    .bind("Acara keluarga di luar kota")
    .execute(&mut *tx)
    .await?;

    for (employee_id, empid, offset, span, reason) in [
        (siti_id, "EMP-0003", 14i64, 2i64, "Kontrol kesehatan rutin"),
        (
            bagas_id,
            "EMP-0002",
            21i64,
            1i64,
            "Menghadiri wisuda keluarga",
        ),
    ] {
        let start = next_monday(today) + Duration::days(offset);
        let end = start + Duration::days(span - 1);
        let days = total_days(start, end).unwrap_or(1);
        sqlx::query(
            "INSERT INTO alr46_att.leave_requests
             (employee_id, empid, leave_type_id, start_date, end_date, days, reason, status)
             VALUES ($1, $2, $3, $4::date, $5::date, $6, $7, 'pending')",
        )
        .bind(employee_id)
        .bind(empid)
        .bind(ct_id)
        .bind(start.format("%Y-%m-%d").to_string())
        .bind(end.format("%Y-%m-%d").to_string())
        .bind(days)
        .bind(reason)
        .execute(&mut *tx)
        .await?;
    }

    let approved_day = weekday_before(today, 31);
    sqlx::query(
        "INSERT INTO alr46_att.leave_requests
         (employee_id, empid, leave_type_id, start_date, end_date, days, reason,
          status, approver_id, approved_at)
         VALUES ($1, 'EMP-0003', $2, $3::date, $3::date, 1, $4, 'approved', $5, now())",
    )
    .bind(siti_id)
    .bind(iz_id)
    .bind(approved_day.format("%Y-%m-%d").to_string())
    .bind("Urusan administrasi pribadi")
    .bind(bagas_id)
    .execute(&mut *tx)
    .await?;

    let rejected_day = weekday_before(today, 11);
    sqlx::query(
        "INSERT INTO alr46_att.leave_requests
         (employee_id, empid, leave_type_id, start_date, end_date, days, reason,
          status, approver_id, approved_at)
         VALUES ($1, 'EMP-0002', $2, $3::date, $3::date, 1, $4, 'rejected', $5, now())",
    )
    .bind(bagas_id)
    .bind(ct_id)
    .bind(rejected_day.format("%Y-%m-%d").to_string())
    .bind("Keperluan yang bentrok dengan rilis")
    .bind(bagas_id)
    .execute(&mut *tx)
    .await?;

    for (employee_id, empid, time_in, time_out, late) in [
        (bagas_id, "EMP-0002", "08:02", Some("17:05"), false),
        (siti_id, "EMP-0003", "08:17", None, true),
    ] {
        sqlx::query(
            "INSERT INTO alr46_att.daily_attendance
             (employee_id, empid, work_date, time_in, time_out, status, source)
             VALUES ($1, $2, $3::date, $4::time, $5::time, $6, 'seed')",
        )
        .bind(employee_id)
        .bind(empid)
        .bind(today.format("%Y-%m-%d").to_string())
        .bind(time_in)
        .bind(time_out)
        .bind(if late { "late" } else { "present" })
        .execute(&mut *tx)
        .await?;
    }
    for offset in 1..=3i64 {
        let day = weekday_before(today, offset);
        sqlx::query(
            "INSERT INTO alr46_att.daily_attendance
             (employee_id, empid, work_date, time_in, time_out, status, source)
             VALUES ($1, 'EMP-0001', $2::date, '07:58', '17:10', 'present', 'seed')",
        )
        .bind(rizky_id)
        .bind(day.format("%Y-%m-%d").to_string())
        .execute(&mut *tx)
        .await?;
    }

    for (employee_id, name, role) in [
        (rizky_id, "Rizky Aditya", "Frontend Developer"),
        (bagas_id, "Bagas Pratama", "Programmer"),
        (siti_id, "Siti Rahma", "QA Engineer"),
    ] {
        sqlx::query(
            "INSERT INTO alr46_adm.audit_log
             (schema_name, table_name, row_id, action, actor_name, detail)
             VALUES ('alr46_emp', 'employee', $1, 'create', 'System Seed', $2)",
        )
        .bind(employee_id)
        .bind(format!("Seed karyawan: {name} ({role})"))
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
            "INSERT INTO alr46_adm.audit_log
             (schema_name, table_name, action, actor_name, detail)
             VALUES ('alr46_adm', $1, $2, 'System Seed', $3)",
        )
        .bind(entity)
        .bind(action)
        .bind(detail)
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

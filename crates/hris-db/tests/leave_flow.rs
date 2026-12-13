//! Uji integrasi PostgreSQL multi-database: seed, cuti, audit, soft delete.
//! Setiap test membuat 5 database sementara dengan prefix unik.

use chrono::{Datelike, Local, NaiveDate};
use hris_db::{Actor, Db, DbConfig, seed};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

const SUFFIXES: [&str; 5] = ["adm", "org", "emp", "att", "lve"];

fn test_config() -> DbConfig {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis();
    DbConfig {
        prefix: format!("alrust46_it{stamp}"),
        ..DbConfig::default()
    }
}

async fn admin_pool(config: &DbConfig) -> PgPool {
    PgPoolOptions::new()
        .max_connections(1)
        .connect_with(config.options("postgres"))
        .await
        .expect("koneksi ke database postgres")
}

async fn create_databases(pool: &PgPool, config: &DbConfig) {
    for suffix in SUFFIXES {
        let database = config.database(suffix);
        sqlx::query(&format!("CREATE DATABASE {database}"))
            .execute(pool)
            .await
            .unwrap_or_else(|error| panic!("gagal membuat {database}: {error}"));
    }
}

async fn drop_databases(pool: &PgPool, config: &DbConfig) {
    for suffix in SUFFIXES {
        let database = config.database(suffix);
        let _ = sqlx::query(&format!("DROP DATABASE IF EXISTS {database} WITH (FORCE)"))
            .execute(pool)
            .await;
    }
}

#[tokio::test]
async fn seed_creates_three_roles_and_leave_flow_is_audited() {
    let config = test_config();
    let admin = admin_pool(&config).await;
    create_databases(&admin, &config).await;

    let db = Db::connect(config.clone()).await.expect("koneksi multi-db");
    let report = seed(&db).await.expect("seed");
    assert!(report.inserted);
    assert_eq!(report.employees, 3);

    let employees = db.list_employees("", None, "", 10).await.unwrap();
    assert_eq!(employees.len(), 3);
    for position in ["Frontend Developer", "Programmer", "QA Engineer"] {
        assert!(
            employees
                .iter()
                .any(|employee| employee.position_name.as_deref() == Some(position)),
            "posisi {position} harus ada"
        );
    }
    assert!(
        employees
            .iter()
            .all(|employee| employee.department_name.as_deref() == Some("Teknologi Informasi")),
        "nama departemen harus dirakit dari database org"
    );

    let rizky = employees
        .iter()
        .find(|employee| employee.employee_no == "EMP-0001")
        .unwrap();
    let bagas = employees
        .iter()
        .find(|employee| employee.employee_no == "EMP-0002")
        .unwrap();

    let year = Local::now().year();
    let balances = db.leave_balances(rizky.id, year).await.unwrap();
    let annual = balances.iter().find(|row| row.code == "CT").unwrap();
    let used_before = annual.used;

    let start = NaiveDate::from_ymd_opt(year, 1, 5).unwrap();
    let end = NaiveDate::from_ymd_opt(year, 1, 6).unwrap();
    let actor = Actor {
        user_id: None,
        name: "Integration Test".into(),
    };
    let request_id = db
        .create_leave_request(
            rizky.id,
            annual.leave_type_id,
            &start.format("%Y-%m-%d").to_string(),
            &end.format("%Y-%m-%d").to_string(),
            "Uji integrasi alur cuti",
            year,
            &actor,
        )
        .await
        .expect("buat pengajuan");

    let pending = db.pending_leave_for(bagas.id, false, 20).await.unwrap();
    assert!(pending.iter().any(|row| row.id == request_id));
    assert!(
        pending.iter().all(|row| !row.employee_name.is_empty()),
        "nama karyawan harus dirakit dari database emp"
    );

    db.decide_leave(request_id, Some(bagas.id), true, &actor)
        .await
        .expect("setujui cuti");

    let after = db.leave_balances(rizky.id, year).await.unwrap();
    let annual_after = after.iter().find(|row| row.code == "CT").unwrap();
    assert_eq!(annual_after.used, used_before + 2);

    let audit = db.recent_audit(100).await.unwrap();
    assert!(
        audit
            .iter()
            .any(|row| row.action == "leave_approve" && row.entity_id == Some(request_id)),
        "approval harus tercatat di audit"
    );

    db.soft_delete_employee(rizky.id, &actor).await.unwrap();
    assert_eq!(db.count_employees().await.unwrap(), 2);

    drop(db);
    drop_databases(&admin, &config).await;
    admin.close().await;
}

#[tokio::test]
async fn insufficient_balance_is_rejected_transactionally() {
    let config = test_config();
    let admin = admin_pool(&config).await;
    create_databases(&admin, &config).await;

    let db = Db::connect(config.clone()).await.unwrap();
    seed(&db).await.unwrap();
    let employees = db.list_employees("", None, "", 10).await.unwrap();
    let siti = employees
        .iter()
        .find(|employee| employee.employee_no == "EMP-0003")
        .unwrap();
    let year = Local::now().year();
    let balances = db.leave_balances(siti.id, year).await.unwrap();
    let annual = balances.iter().find(|row| row.code == "CT").unwrap();
    let actor = Actor {
        user_id: None,
        name: "Integration Test".into(),
    };
    let start = NaiveDate::from_ymd_opt(year, 2, 2).unwrap();
    let end = NaiveDate::from_ymd_opt(year, 3, 31).unwrap();
    let result = db
        .create_leave_request(
            siti.id,
            annual.leave_type_id,
            &start.format("%Y-%m-%d").to_string(),
            &end.format("%Y-%m-%d").to_string(),
            "Cuti panjang melebihi saldo",
            year,
            &actor,
        )
        .await;
    assert!(matches!(result, Err(hris_db::DbError::InsufficientBalance)));

    drop(db);
    drop_databases(&admin, &config).await;
    admin.close().await;
}

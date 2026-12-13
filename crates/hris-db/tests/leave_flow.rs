//! Uji integrasi database: seed 3 karyawan, alur cuti, audit, soft delete.

use chrono::{Datelike, Local, NaiveDate};
use hris_db::{Actor, Db, seed};
use std::path::PathBuf;

fn temp_database() -> (String, PathBuf) {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("hris-test-{}-{stamp}.db", std::process::id()));
    (format!("sqlite://{}", path.display()), path)
}

#[tokio::test]
async fn seed_creates_three_roles_and_leave_flow_is_audited() {
    let (url, path) = temp_database();
    let db = Db::connect(&url).await.expect("koneksi database");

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
    for suffix in ["", "-shm", "-wal"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

#[tokio::test]
async fn insufficient_balance_is_rejected_transactionally() {
    let (url, path) = temp_database();
    let db = Db::connect(&url).await.unwrap();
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
    let _ = std::fs::remove_file(path);
}

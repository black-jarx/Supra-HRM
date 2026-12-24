use supra_core::models::{EmploymentType, LeaveStatus, NewEmployeeInput};
use supra_core::{Currency, Role};
use supra_db::{atomic_backup, atomic_restore, repo, seed_demo, Database};

#[test]
fn migrations_seed_and_snapshot_succeed() {
    let db = Database::open_in_memory().unwrap();
    assert!(db.integrity_check().unwrap());
    seed_demo(&db).unwrap();
    // Idempotent second call
    seed_demo(&db).unwrap();

    let snap = repo::load_snapshot(&db).unwrap();
    assert_eq!(snap.employees.len(), 10);
    assert!(snap.dashboard.pending_leave_approvals >= 1);
    assert!(!snap.payroll_runs.is_empty());
    assert!(!snap.applications.is_empty());
    assert!(!snap.assets.is_empty());
    assert!(!snap.documents.is_empty());
    assert!(!snap.announcements.is_empty());
    assert!(!snap.audit_logs.is_empty());
}

#[test]
fn rbac_and_audit_logs_are_enforced() {
    let db = Database::open_in_memory().unwrap();
    seed_demo(&db).unwrap();

    let input = NewEmployeeInput {
        first_name: "Test".into(),
        last_name: "User".into(),
        email: "test.user@supralabs.io".into(),
        phone: String::new(),
        department_id: "dept-eng".into(),
        location_id: "loc-hq".into(),
        job_title: "QA Engineer".into(),
        manager_id: Some("emp-002".into()),
        employment_type: EmploymentType::FullTime,
        hire_date: "2026-12-24".into(),
        salary_minor: 11_000_000,
        currency: Currency::USD,
    };

    assert!(repo::create_employee(&db, Role::ReadOnly, &input).is_err());
    let new_id = repo::create_employee(&db, Role::HrManager, &input).unwrap();
    assert!(!new_id.is_empty());

    let snap = repo::load_snapshot(&db).unwrap();
    assert_eq!(snap.employees.len(), 11);
    assert!(snap
        .audit_logs
        .iter()
        .any(|a| a.action == "CREATE_EMPLOYEE" && a.entity_id == new_id));

    repo::decide_leave_request(&db, Role::Manager, "lr-2", LeaveStatus::Approved).unwrap();
}

#[test]
fn atomic_backup_and_restore_pass_integrity_check() {
    let dir = tempfile::tempdir().unwrap();
    let src_path = dir.path().join("supra.db");
    let bak_path = dir.path().join("backup.db");
    let rst_path = dir.path().join("restored.db");

    let db = Database::open(&src_path).unwrap();
    seed_demo(&db).unwrap();

    assert!(atomic_backup(&db, &bak_path).unwrap());
    assert!(atomic_restore(&bak_path, &rst_path).unwrap());

    let restored = Database::open(&rst_path).unwrap();
    assert!(restored.integrity_check().unwrap());
    let snap = repo::load_snapshot(&restored).unwrap();
    assert_eq!(snap.employees.len(), 10);
}

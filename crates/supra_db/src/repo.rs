use chrono::Utc;
use rusqlite::{params, OptionalExtension};
use uuid::Uuid;

use supra_core::audit::NewAuditEntry;
use supra_core::leave::date_ranges_overlap;
use supra_core::models::{
    Announcement, AppSnapshot, ApplicationCard, ApplicationStage, AssetRecord, AttendanceLog,
    AuditLogEntry, CompensationRecord, DashboardSnapshot, Department, DeptHeadcount,
    DocumentRecord, Employee, EmployeeStatus, EmployeeTask, EmploymentType, Goal, JobPosting,
    LeaveBalance, LeavePolicy, LeaveRequest, LeaveStatus, LeaveType, Location, NewEmployeeInput,
    OneOnOne, PayrollItem, PayrollRun, PayrollStatus, PerformanceReview, ReviewCycle,
    ShiftTemplate,
};
use supra_core::money::Currency;
use supra_core::payroll::{compute_payroll_item, periods_per_year, PayrollCalcInput};
use supra_core::rbac::{require, Action, Role};
use supra_core::{Result, SupraError};

use crate::pool::Database;

fn db_err(e: rusqlite::Error) -> SupraError {
    SupraError::Database(e.to_string())
}

fn new_id(prefix: &str) -> String {
    let u = Uuid::new_v4().simple().to_string();
    format!("{prefix}-{}", &u[..8])
}

pub fn append_audit(db: &Database, entry: &NewAuditEntry) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "INSERT INTO audit_logs (actor_id, actor_role, action, entity_type, entity_id, before_json, after_json, summary, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                entry.actor_id,
                entry.actor_role.label(),
                entry.action,
                entry.entity_type,
                entry.entity_id,
                entry.before_json,
                entry.after_json,
                entry.summary,
                now
            ],
        )
        .map_err(db_err)?;
    Ok(())
}

pub fn load_snapshot(db: &Database) -> Result<AppSnapshot> {
    let conn = db.conn();

    let org_name: String = conn
        .query_row("SELECT value FROM settings WHERE key = 'org_name'", [], |r| r.get(0))
        .optional()
        .map_err(db_err)?
        .unwrap_or_else(|| "Supra HRM".to_string());

    let db_healthy = db.integrity_check().unwrap_or(false);

    // Departments
    let mut stmt = conn
        .prepare("SELECT id, name, code, color_hex, head_id, archived FROM departments WHERE archived = 0 ORDER BY name")
        .map_err(db_err)?;
    let departments: Vec<Department> = stmt
        .query_map([], |r| {
            Ok(Department {
                id: r.get(0)?,
                name: r.get(1)?,
                code: r.get(2)?,
                color_hex: r.get(3)?,
                head_id: r.get(4)?,
                archived: r.get::<_, i64>(5)? != 0,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Locations
    let mut stmt = conn
        .prepare("SELECT id, name, country, timezone FROM locations WHERE archived = 0 ORDER BY name")
        .map_err(db_err)?;
    let locations: Vec<Location> = stmt
        .query_map([], |r| {
            Ok(Location {
                id: r.get(0)?,
                name: r.get(1)?,
                country: r.get(2)?,
                timezone: r.get(3)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Employees
    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.employee_number, e.first_name, e.last_name, e.email, e.phone,
                    e.department_id, d.name, e.location_id, l.name, e.job_title,
                    e.manager_id, (m.first_name || ' ' || m.last_name),
                    e.employment_type, e.status, e.hire_date, e.probation_end,
                    e.salary_minor, e.currency, e.pay_frequency, e.tax_code
             FROM employees e
             JOIN departments d ON d.id = e.department_id
             JOIN locations l ON l.id = e.location_id
             LEFT JOIN employees m ON m.id = e.manager_id
             WHERE e.archived = 0
             ORDER BY e.employee_number",
        )
        .map_err(db_err)?;
    let employees: Vec<Employee> = stmt
        .query_map([], |r| {
            let emp_type: String = r.get(13)?;
            let status: String = r.get(14)?;
            let curr: String = r.get(18)?;
            Ok(Employee {
                id: r.get(0)?,
                employee_number: r.get(1)?,
                first_name: r.get(2)?,
                last_name: r.get(3)?,
                email: r.get(4)?,
                phone: r.get(5)?,
                department_id: r.get(6)?,
                department_name: r.get(7)?,
                location_id: r.get(8)?,
                location_name: r.get(9)?,
                job_title: r.get(10)?,
                manager_id: r.get(11)?,
                manager_name: r.get(12)?,
                employment_type: EmploymentType::from_db(&emp_type),
                status: EmployeeStatus::from_db(&status),
                hire_date: r.get(15)?,
                probation_end: r.get(16)?,
                salary_minor: r.get(17)?,
                currency: Currency::from_code(&curr),
                pay_frequency: r.get(19)?,
                tax_code: r.get(20)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Compensation history
    let mut stmt = conn
        .prepare(
            "SELECT id, employee_id, effective_date, salary_minor, currency, reason, created_by
             FROM compensation_history ORDER BY effective_date DESC",
        )
        .map_err(db_err)?;
    let compensation_history: Vec<CompensationRecord> = stmt
        .query_map([], |r| {
            let curr: String = r.get(4)?;
            Ok(CompensationRecord {
                id: r.get(0)?,
                employee_id: r.get(1)?,
                effective_date: r.get(2)?,
                salary_minor: r.get(3)?,
                currency: Currency::from_code(&curr),
                reason: r.get(5)?,
                created_by: r.get(6)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Tasks
    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.employee_id, e.first_name || ' ' || e.last_name,
                    t.title, t.kind, t.owner_role, t.due_date, t.completed,
                    t.final_pay_ready, t.asset_returned, t.notes
             FROM employee_tasks t
             JOIN employees e ON e.id = t.employee_id
             ORDER BY t.completed ASC, t.due_date ASC",
        )
        .map_err(db_err)?;
    let tasks: Vec<EmployeeTask> = stmt
        .query_map([], |r| {
            Ok(EmployeeTask {
                id: r.get(0)?,
                employee_id: r.get(1)?,
                employee_name: r.get(2)?,
                title: r.get(3)?,
                kind: r.get(4)?,
                owner_role: r.get(5)?,
                due_date: r.get(6)?,
                completed: r.get::<_, i64>(7)? != 0,
                final_pay_ready: r.get::<_, i64>(8)? != 0,
                asset_returned: r.get::<_, i64>(9)? != 0,
                notes: r.get(10)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Shifts
    let mut stmt = conn
        .prepare("SELECT id, name, start_hhmm, end_hhmm, break_minutes, grace_minutes FROM shifts ORDER BY name")
        .map_err(db_err)?;
    let shifts: Vec<ShiftTemplate> = stmt
        .query_map([], |r| {
            Ok(ShiftTemplate {
                id: r.get(0)?,
                name: r.get(1)?,
                start_hhmm: r.get(2)?,
                end_hhmm: r.get(3)?,
                break_minutes: r.get(4)?,
                grace_minutes: r.get(5)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Attendance
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.employee_id, e.first_name || ' ' || e.last_name,
                    a.work_date, a.clock_in, a.clock_out, a.worked_minutes,
                    a.overtime_minutes, a.late_flag, a.reason_code, a.note
             FROM attendance_logs a
             JOIN employees e ON e.id = a.employee_id
             ORDER BY a.work_date DESC, e.last_name ASC",
        )
        .map_err(db_err)?;
    let attendance: Vec<AttendanceLog> = stmt
        .query_map([], |r| {
            Ok(AttendanceLog {
                id: r.get(0)?,
                employee_id: r.get(1)?,
                employee_name: r.get(2)?,
                work_date: r.get(3)?,
                clock_in: r.get(4)?,
                clock_out: r.get(5)?,
                worked_minutes: r.get(6)?,
                overtime_minutes: r.get(7)?,
                late_flag: r.get::<_, i64>(8)? != 0,
                reason_code: r.get(9)?,
                note: r.get(10)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Leave types & policies
    let mut stmt = conn
        .prepare("SELECT id, code, name, paid, color_hex FROM leave_types ORDER BY name")
        .map_err(db_err)?;
    let leave_types: Vec<LeaveType> = stmt
        .query_map([], |r| {
            Ok(LeaveType {
                id: r.get(0)?,
                code: r.get(1)?,
                name: r.get(2)?,
                paid: r.get::<_, i64>(3)? != 0,
                color_hex: r.get(4)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.leave_type_id, t.name, p.name, p.accrual_minutes_monthly,
                    p.carryover_cap_minutes, p.max_balance_minutes, p.requires_approval
             FROM leave_policies p
             JOIN leave_types t ON t.id = p.leave_type_id",
        )
        .map_err(db_err)?;
    let leave_policies: Vec<LeavePolicy> = stmt
        .query_map([], |r| {
            Ok(LeavePolicy {
                id: r.get(0)?,
                leave_type_id: r.get(1)?,
                leave_type_name: r.get(2)?,
                name: r.get(3)?,
                accrual_minutes_monthly: r.get(4)?,
                carryover_cap_minutes: r.get(5)?,
                max_balance_minutes: r.get(6)?,
                requires_approval: r.get::<_, i64>(7)? != 0,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT b.employee_id, e.first_name || ' ' || e.last_name,
                    b.leave_type_id, t.name, b.year, b.accrued_minutes,
                    b.used_minutes, b.carryover_minutes
             FROM leave_balances b
             JOIN employees e ON e.id = b.employee_id
             JOIN leave_types t ON t.id = b.leave_type_id
             ORDER BY e.last_name ASC",
        )
        .map_err(db_err)?;
    let leave_balances: Vec<LeaveBalance> = stmt
        .query_map([], |r| {
            Ok(LeaveBalance {
                employee_id: r.get(0)?,
                employee_name: r.get(1)?,
                leave_type_id: r.get(2)?,
                leave_type_name: r.get(3)?,
                year: r.get(4)?,
                accrued_minutes: r.get(5)?,
                used_minutes: r.get(6)?,
                carryover_minutes: r.get(7)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT r.id, r.employee_id, e.first_name || ' ' || e.last_name,
                    r.leave_type_id, t.name, r.start_date, r.end_date,
                    r.minutes, r.status, r.reason, r.created_at
             FROM leave_requests r
             JOIN employees e ON e.id = r.employee_id
             JOIN leave_types t ON t.id = r.leave_type_id
             ORDER BY r.start_date DESC",
        )
        .map_err(db_err)?;
    let mut leave_requests: Vec<LeaveRequest> = stmt
        .query_map([], |r| {
            let st: String = r.get(8)?;
            Ok(LeaveRequest {
                id: r.get(0)?,
                employee_id: r.get(1)?,
                employee_name: r.get(2)?,
                leave_type_id: r.get(3)?,
                leave_type_name: r.get(4)?,
                start_date: r.get(5)?,
                end_date: r.get(6)?,
                minutes: r.get(7)?,
                status: LeaveStatus::from_db(&st),
                reason: r.get(9)?,
                overlap_warning: false,
                created_at: r.get(10)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Compute overlap warnings
    let ranges: Vec<(String, String, String, LeaveStatus)> = leave_requests
        .iter()
        .map(|lr| (lr.id.clone(), lr.start_date.clone(), lr.end_date.clone(), lr.status))
        .collect();
    for lr in &mut leave_requests {
        lr.overlap_warning = ranges.iter().any(|(oid, os, oe, ost)| {
            oid != &lr.id
                && matches!(ost, LeaveStatus::Approved | LeaveStatus::Pending)
                && date_ranges_overlap(&lr.start_date, &lr.end_date, os, oe)
        });
    }

    // Payroll runs & items
    let mut stmt = conn
        .prepare(
            "SELECT id, period_label, period_start, period_end, pay_date, status, currency,
                    gross_minor, tax_minor, deduction_minor, net_minor, template_note
             FROM payroll_runs ORDER BY period_start DESC",
        )
        .map_err(db_err)?;
    let payroll_runs: Vec<PayrollRun> = stmt
        .query_map([], |r| {
            let st: String = r.get(5)?;
            let curr: String = r.get(6)?;
            Ok(PayrollRun {
                id: r.get(0)?,
                period_label: r.get(1)?,
                period_start: r.get(2)?,
                period_end: r.get(3)?,
                pay_date: r.get(4)?,
                status: PayrollStatus::from_db(&st),
                currency: Currency::from_code(&curr),
                gross_minor: r.get(7)?,
                tax_minor: r.get(8)?,
                deduction_minor: r.get(9)?,
                net_minor: r.get(10)?,
                template_note: r.get(11)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.run_id, p.employee_id, e.first_name || ' ' || e.last_name, e.employee_number,
                    p.base_minor, p.overtime_minor, p.bonus_minor, p.gross_minor,
                    p.tax_minor, p.deduction_minor, p.net_minor, p.currency, p.tax_rate_bps
             FROM payroll_items p
             JOIN employees e ON e.id = p.employee_id
             ORDER BY e.employee_number ASC",
        )
        .map_err(db_err)?;
    let payroll_items: Vec<PayrollItem> = stmt
        .query_map([], |r| {
            let curr: String = r.get(12)?;
            Ok(PayrollItem {
                id: r.get(0)?,
                run_id: r.get(1)?,
                employee_id: r.get(2)?,
                employee_name: r.get(3)?,
                employee_number: r.get(4)?,
                base_minor: r.get(5)?,
                overtime_minor: r.get(6)?,
                bonus_minor: r.get(7)?,
                gross_minor: r.get(8)?,
                tax_minor: r.get(9)?,
                deduction_minor: r.get(10)?,
                net_minor: r.get(11)?,
                currency: Currency::from_code(&curr),
                tax_rate_bps: r.get(13)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Jobs & Applications
    let mut stmt = conn
        .prepare(
            "SELECT j.id, j.title, d.name, l.name, j.status, j.headcount,
                    j.band_min_minor, j.band_max_minor, j.currency,
                    (SELECT COUNT(*) FROM applications a WHERE a.job_id = j.id)
             FROM job_postings j
             JOIN departments d ON d.id = j.department_id
             JOIN locations l ON l.id = j.location_id
             ORDER BY j.created_at DESC",
        )
        .map_err(db_err)?;
    let jobs: Vec<JobPosting> = stmt
        .query_map([], |r| {
            let curr: String = r.get(8)?;
            Ok(JobPosting {
                id: r.get(0)?,
                title: r.get(1)?,
                department_name: r.get(2)?,
                location_name: r.get(3)?,
                status: r.get(4)?,
                headcount: r.get(5)?,
                band_min_minor: r.get(6)?,
                band_max_minor: r.get(7)?,
                currency: Currency::from_code(&curr),
                applicant_count: r.get(9)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.job_id, j.title, a.candidate_id, c.full_name, c.email,
                    c.source, a.stage, a.rating, a.notes
             FROM applications a
             JOIN job_postings j ON j.id = a.job_id
             JOIN candidates c ON c.id = a.candidate_id
             ORDER BY a.updated_at DESC",
        )
        .map_err(db_err)?;
    let applications: Vec<ApplicationCard> = stmt
        .query_map([], |r| {
            let st: String = r.get(7)?;
            Ok(ApplicationCard {
                id: r.get(0)?,
                job_id: r.get(1)?,
                job_title: r.get(2)?,
                candidate_id: r.get(3)?,
                candidate_name: r.get(4)?,
                candidate_email: r.get(5)?,
                source: r.get(6)?,
                stage: ApplicationStage::from_db(&st),
                rating: r.get(8)?,
                notes: r.get(9)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Performance
    let mut stmt = conn
        .prepare("SELECT id, name, start_date, end_date, status FROM review_cycles ORDER BY start_date DESC")
        .map_err(db_err)?;
    let review_cycles: Vec<ReviewCycle> = stmt
        .query_map([], |r| {
            Ok(ReviewCycle {
                id: r.get(0)?,
                name: r.get(1)?,
                start_date: r.get(2)?,
                end_date: r.get(3)?,
                status: r.get(4)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT p.id, c.name, p.employee_id, e.first_name || ' ' || e.last_name,
                    (rv.first_name || ' ' || rv.last_name), p.self_rating, p.manager_rating,
                    p.status, p.summary
             FROM performance_reviews p
             JOIN review_cycles c ON c.id = p.cycle_id
             JOIN employees e ON e.id = p.employee_id
             LEFT JOIN employees rv ON rv.id = p.reviewer_id",
        )
        .map_err(db_err)?;
    let reviews: Vec<PerformanceReview> = stmt
        .query_map([], |r| {
            Ok(PerformanceReview {
                id: r.get(0)?,
                cycle_name: r.get(1)?,
                employee_id: r.get(2)?,
                employee_name: r.get(3)?,
                reviewer_name: r.get(4)?,
                self_rating: r.get(5)?,
                manager_rating: r.get(6)?,
                status: r.get(7)?,
                summary: r.get(8)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT g.id, g.employee_id, e.first_name || ' ' || e.last_name,
                    g.title, g.description, g.progress_pct, g.due_date, g.status
             FROM goals g
             JOIN employees e ON e.id = g.employee_id
             ORDER BY g.due_date ASC",
        )
        .map_err(db_err)?;
    let goals: Vec<Goal> = stmt
        .query_map([], |r| {
            Ok(Goal {
                id: r.get(0)?,
                employee_id: r.get(1)?,
                employee_name: r.get(2)?,
                title: r.get(3)?,
                description: r.get(4)?,
                progress_pct: r.get(5)?,
                due_date: r.get(6)?,
                status: r.get(7)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut stmt = conn
        .prepare(
            "SELECT o.id, e.first_name || ' ' || e.last_name,
                    (m.first_name || ' ' || m.last_name), o.meeting_date, o.notes, o.action_items
             FROM one_on_ones o
             JOIN employees e ON e.id = o.employee_id
             LEFT JOIN employees m ON m.id = o.manager_id
             ORDER BY o.meeting_date DESC",
        )
        .map_err(db_err)?;
    let one_on_ones: Vec<OneOnOne> = stmt
        .query_map([], |r| {
            Ok(OneOnOne {
                id: r.get(0)?,
                employee_name: r.get(1)?,
                manager_name: r.get(2)?,
                meeting_date: r.get(3)?,
                notes: r.get(4)?,
                action_items: r.get(5)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Documents
    let mut stmt = conn
        .prepare(
            "SELECT d.id, d.title, d.category, (e.first_name || ' ' || e.last_name),
                    d.file_name, d.expires_on, d.requires_ack,
                    (SELECT COUNT(*) FROM policy_acknowledgments pa WHERE pa.document_id = d.id),
                    d.version_tag
             FROM documents d
             LEFT JOIN employees e ON e.id = d.employee_id
             WHERE d.archived = 0
             ORDER BY d.created_at DESC",
        )
        .map_err(db_err)?;
    let documents: Vec<DocumentRecord> = stmt
        .query_map([], |r| {
            Ok(DocumentRecord {
                id: r.get(0)?,
                title: r.get(1)?,
                category: r.get(2)?,
                employee_name: r.get(3)?,
                file_name: r.get(4)?,
                expires_on: r.get(5)?,
                requires_ack: r.get::<_, i64>(6)? != 0,
                ack_count: r.get(7)?,
                version_tag: r.get(8)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Assets
    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.asset_tag, a.name, a.category, a.serial_number, a.warranty_end,
                    a.value_minor, a.currency, a.status, a.condition_note,
                    a.assigned_to_id, (e.first_name || ' ' || e.last_name)
             FROM assets a
             LEFT JOIN employees e ON e.id = a.assigned_to_id
             WHERE a.archived = 0
             ORDER BY a.asset_tag ASC",
        )
        .map_err(db_err)?;
    let assets: Vec<AssetRecord> = stmt
        .query_map([], |r| {
            let curr: String = r.get(7)?;
            Ok(AssetRecord {
                id: r.get(0)?,
                asset_tag: r.get(1)?,
                name: r.get(2)?,
                category: r.get(3)?,
                serial_number: r.get(4)?,
                warranty_end: r.get(5)?,
                value_minor: r.get(6)?,
                currency: Currency::from_code(&curr),
                status: r.get(8)?,
                condition_note: r.get(9)?,
                assigned_to_id: r.get(10)?,
                assigned_to_name: r.get(11)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Announcements
    let mut stmt = conn
        .prepare(
            "SELECT id, title, body, author, pinned, created_at
             FROM announcements ORDER BY pinned DESC, created_at DESC",
        )
        .map_err(db_err)?;
    let announcements: Vec<Announcement> = stmt
        .query_map([], |r| {
            Ok(Announcement {
                id: r.get(0)?,
                title: r.get(1)?,
                body: r.get(2)?,
                author: r.get(3)?,
                pinned: r.get::<_, i64>(4)? != 0,
                created_at: r.get(5)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Audit Logs
    let mut stmt = conn
        .prepare(
            "SELECT id, actor_id, actor_role, action, entity_type, entity_id, summary, created_at
             FROM audit_logs ORDER BY id DESC LIMIT 100",
        )
        .map_err(db_err)?;
    let audit_logs: Vec<AuditLogEntry> = stmt
        .query_map([], |r| {
            Ok(AuditLogEntry {
                id: r.get(0)?,
                actor_id: r.get(1)?,
                actor_role: r.get(2)?,
                action: r.get(3)?,
                entity_type: r.get(4)?,
                entity_id: r.get(5)?,
                summary: r.get(6)?,
                created_at: r.get(7)?,
            })
        })
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    // Dashboard KPIs
    let total_headcount = employees.len() as i64;
    let active_count = employees
        .iter()
        .filter(|e| e.status == EmployeeStatus::Active)
        .count() as i64;
    let onboarding_count = employees
        .iter()
        .filter(|e| e.status == EmployeeStatus::Onboarding)
        .count() as i64;
    let on_leave_today = employees
        .iter()
        .filter(|e| e.status == EmployeeStatus::OnLeave)
        .count() as i64;
    let probation_endings = employees
        .iter()
        .filter(|e| e.probation_end.is_some())
        .count() as i64;
    let open_roles = jobs.iter().filter(|j| j.status == "open").count() as i64;
    let pending_leave_approvals = leave_requests
        .iter()
        .filter(|lr| lr.status == LeaveStatus::Pending)
        .count() as i64;
    let expiring_docs = documents
        .iter()
        .filter(|d| d.expires_on.is_some())
        .count() as i64;

    let dept_breakdown: Vec<DeptHeadcount> = departments
        .iter()
        .map(|d| {
            let matching: Vec<&Employee> = employees
                .iter()
                .filter(|e| e.department_id == d.id)
                .collect();
            DeptHeadcount {
                department: d.name.clone(),
                color_hex: d.color_hex.clone(),
                count: matching.len() as i64,
                budget_minor: matching.iter().map(|e| e.salary_minor).sum(),
            }
        })
        .collect();

    let late_count = attendance.iter().filter(|a| a.late_flag).count() as i64;
    let attendance_rate_pct = if attendance.is_empty() {
        100
    } else {
        (((attendance.len() as i64 - late_count) * 100) / attendance.len() as i64).clamp(0, 100)
    };

    Ok(AppSnapshot {
        org_name,
        db_path: db.path().display().to_string(),
        db_healthy,
        dashboard: DashboardSnapshot {
            total_headcount,
            active_count,
            onboarding_count,
            open_roles,
            pending_leave_approvals,
            on_leave_today,
            expiring_docs,
            probation_endings,
            attendance_rate_pct,
            dept_breakdown,
        },
        departments,
        locations,
        employees,
        compensation_history,
        tasks,
        shifts,
        attendance,
        leave_types,
        leave_policies,
        leave_balances,
        leave_requests,
        payroll_runs,
        payroll_items,
        jobs,
        applications,
        review_cycles,
        reviews,
        goals,
        one_on_ones,
        documents,
        assets,
        announcements,
        audit_logs,
    })
}

pub fn create_employee(db: &Database, actor_role: Role, input: &NewEmployeeInput) -> Result<String> {
    require(actor_role, Action::EditEmployee)?;
    if input.first_name.trim().is_empty() || input.last_name.trim().is_empty() {
        return Err(SupraError::Validation {
            field: "name".into(),
            message: "first and last name are required".into(),
        });
    }
    if !input.email.contains('@') {
        return Err(SupraError::Validation {
            field: "email".into(),
            message: "invalid email address".into(),
        });
    }

    let id = new_id("emp");
    let count: i64 = db
        .conn()
        .query_row("SELECT COUNT(*) FROM employees", [], |r| r.get(0))
        .map_err(db_err)?;
    let emp_no = format!("SH-{:03}", count + 1);
    let now = Utc::now().to_rfc3339();

    db.conn()
        .execute(
            "INSERT INTO employees (
                id, employee_number, first_name, last_name, email, phone,
                department_id, location_id, job_title, manager_id, employment_type,
                status, hire_date, salary_minor, currency, pay_frequency, tax_code,
                archived, created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,'onboarding',?12,?13,?14,'monthly','STD',0,?15,?15)",
            params![
                id,
                emp_no,
                input.first_name.trim(),
                input.last_name.trim(),
                input.email.trim(),
                input.phone.trim(),
                input.department_id,
                input.location_id,
                input.job_title.trim(),
                input.manager_id,
                input.employment_type.as_db(),
                input.hire_date,
                input.salary_minor.max(0),
                input.currency.as_code(),
                now
            ],
        )
        .map_err(db_err)?;

    db.conn()
        .execute(
            "INSERT INTO compensation_history (id, employee_id, effective_date, salary_minor, currency, reason, created_by, created_at)
             VALUES (?1,?2,?3,?4,?5,'Initial Hire',?6,?7)",
            params![
                new_id("comp"),
                id,
                input.hire_date,
                input.salary_minor.max(0),
                input.currency.as_code(),
                actor_role.label(),
                now
            ],
        )
        .map_err(db_err)?;

    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "CREATE_EMPLOYEE",
            "employee",
            &id,
            format!("Added employee {} {} ({})", input.first_name, input.last_name, emp_no),
        ),
    )?;
    Ok(id)
}

pub fn archive_employee(db: &Database, actor_role: Role, employee_id: &str) -> Result<()> {
    require(actor_role, Action::ArchiveEmployee)?;
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "UPDATE employees SET archived = 1, status = 'terminated', updated_at = ?1 WHERE id = ?2",
            params![now, employee_id],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "ARCHIVE_EMPLOYEE",
            "employee",
            employee_id,
            format!("Archived employee record {employee_id}"),
        ),
    )
}

pub fn toggle_task(db: &Database, actor_role: Role, task_id: &str, completed: bool) -> Result<()> {
    require(actor_role, Action::EditEmployee)?;
    let done_at = if completed {
        Some(Utc::now().to_rfc3339())
    } else {
        None
    };
    db.conn()
        .execute(
            "UPDATE employee_tasks SET completed = ?1, completed_at = ?2 WHERE id = ?3",
            params![if completed { 1_i64 } else { 0_i64 }, done_at, task_id],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "TOGGLE_TASK",
            "employee_task",
            task_id,
            format!("Marked task {task_id} completed={completed}"),
        ),
    )
}

pub fn clock_in(
    db: &Database,
    actor_role: Role,
    employee_id: &str,
    work_date: &str,
    time_hhmm: &str,
) -> Result<()> {
    require(actor_role, Action::EditAttendance)?;
    let late = time_hhmm > "09:10";
    db.conn()
        .execute(
            "INSERT INTO attendance_logs (id, employee_id, work_date, shift_id, clock_in, late_flag, reason_code, note)
             VALUES (?1, ?2, ?3, 'shift-std', ?4, ?5, '', '')
             ON CONFLICT(employee_id, work_date) DO UPDATE SET clock_in = excluded.clock_in, late_flag = excluded.late_flag",
            params![new_id("att"), employee_id, work_date, time_hhmm, if late { 1_i64 } else { 0_i64 }],
        )
        .map_err(db_err)?;
    Ok(())
}

pub fn clock_out(
    db: &Database,
    actor_role: Role,
    employee_id: &str,
    work_date: &str,
    time_hhmm: &str,
) -> Result<()> {
    require(actor_role, Action::EditAttendance)?;
    let clock_in_opt: Option<String> = db
        .conn()
        .query_row(
            "SELECT clock_in FROM attendance_logs WHERE employee_id = ?1 AND work_date = ?2",
            params![employee_id, work_date],
            |r| r.get(0),
        )
        .optional()
        .map_err(db_err)?
        .flatten();

    let worked = match clock_in_opt {
        Some(ref cin) => diff_hhmm_minutes(cin, time_hhmm).saturating_sub(30).max(0),
        None => 480,
    };
    let overtime = (worked - 480).max(0);
    db.conn()
        .execute(
            "UPDATE attendance_logs SET clock_out = ?1, worked_minutes = ?2, overtime_minutes = ?3
             WHERE employee_id = ?4 AND work_date = ?5",
            params![time_hhmm, worked, overtime, employee_id, work_date],
        )
        .map_err(db_err)?;
    Ok(())
}

fn diff_hhmm_minutes(start: &str, end: &str) -> i64 {
    let parse = |s: &str| -> i64 {
        let mut parts = s.split(':');
        let h: i64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(9);
        let m: i64 = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        h * 60 + m
    };
    (parse(end) - parse(start)).max(0)
}

#[allow(clippy::too_many_arguments)]
pub fn create_leave_request(
    db: &Database,
    actor_role: Role,
    employee_id: &str,
    leave_type_id: &str,
    start_date: &str,
    end_date: &str,
    minutes: i64,
    reason: &str,
) -> Result<String> {
    require(actor_role, Action::ViewDirectory)?;
    if end_date < start_date {
        return Err(SupraError::Validation {
            field: "end_date".into(),
            message: "end date cannot be before start date".into(),
        });
    }
    let id = new_id("lr");
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "INSERT INTO leave_requests (id, employee_id, leave_type_id, start_date, end_date, minutes, status, reason, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,'pending',?7,?8)",
            params![id, employee_id, leave_type_id, start_date, end_date, minutes.max(480), reason, now],
        )
        .map_err(db_err)?;
    Ok(id)
}

pub fn decide_leave_request(
    db: &Database,
    actor_role: Role,
    request_id: &str,
    decision: LeaveStatus,
) -> Result<()> {
    require(actor_role, Action::ApproveLeave)?;
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "UPDATE leave_requests SET status = ?1, decided_at = ?2 WHERE id = ?3",
            params![decision.as_db(), now, request_id],
        )
        .map_err(db_err)?;

    if decision == LeaveStatus::Approved {
        if let Ok((emp_id, lt_id, mins)) = db.conn().query_row(
            "SELECT employee_id, leave_type_id, minutes FROM leave_requests WHERE id = ?1",
            [request_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)),
        ) {
            let _ = db.conn().execute(
                "UPDATE leave_balances SET used_minutes = used_minutes + ?1
                 WHERE employee_id = ?2 AND leave_type_id = ?3 AND year = 2026",
                params![mins, emp_id, lt_id],
            );
        }
    }

    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "DECIDE_LEAVE",
            "leave_request",
            request_id,
            format!("Leave request {request_id} marked {}", decision.label()),
        ),
    )
}

pub fn advance_payroll_run(db: &Database, actor_role: Role, run_id: &str) -> Result<()> {
    let current_str: String = db
        .conn()
        .query_row("SELECT status FROM payroll_runs WHERE id = ?1", [run_id], |r| r.get(0))
        .map_err(db_err)?;
    let current = PayrollStatus::from_db(&current_str);
    let next = current.next().ok_or_else(|| {
        SupraError::Conflict("payroll run is already in final 'Paid' state".to_string())
    })?;
    if next == PayrollStatus::Locked || next == PayrollStatus::Paid {
        require(actor_role, Action::LockPayroll)?;
    } else {
        require(actor_role, Action::RunPayroll)?;
    }
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "UPDATE payroll_runs SET status = ?1, updated_at = ?2 WHERE id = ?3",
            params![next.as_db(), now, run_id],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "ADVANCE_PAYROLL",
            "payroll_run",
            run_id,
            format!("Payroll run {run_id}: {} -> {}", current.label(), next.label()),
        ),
    )
}

pub fn create_payroll_run(
    db: &Database,
    actor_role: Role,
    period_label: &str,
    period_start: &str,
    period_end: &str,
    pay_date: &str,
    tax_rate_bps: i64,
) -> Result<String> {
    require(actor_role, Action::RunPayroll)?;
    let run_id = new_id("pr");
    let now = Utc::now().to_rfc3339();
    let note = format!(
        "Configurable tax template ({:.2}% flat — not legal filing)",
        (tax_rate_bps.clamp(0, 10_000) as f64) / 100.0
    );

    db.conn()
        .execute(
            "INSERT INTO payroll_runs (id, period_label, period_start, period_end, pay_date, status, currency, gross_minor, tax_minor, deduction_minor, net_minor, template_note, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,'draft','USD',0,0,0,0,?6,?7,?7)",
            params![run_id, period_label, period_start, period_end, pay_date, note, now],
        )
        .map_err(db_err)?;

    let mut stmt = db
        .conn()
        .prepare("SELECT id, salary_minor, currency, pay_frequency FROM employees WHERE archived = 0 AND status != 'terminated'")
        .map_err(db_err)?;
    let rows: Vec<(String, i64, String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(db_err)?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(db_err)?;

    let mut sum_g = 0_i64;
    let mut sum_t = 0_i64;
    let mut sum_d = 0_i64;
    let mut sum_n = 0_i64;

    for (emp_id, salary_minor, curr, freq) in rows {
        let calc = compute_payroll_item(&PayrollCalcInput {
            annual_salary_minor: salary_minor,
            pay_periods_per_year: periods_per_year(&freq),
            overtime_minor: 0,
            bonus_minor: 0,
            deduction_minor: 25_000,
            tax_rate_bps,
            currency: Currency::from_code(&curr),
        })?;
        sum_g += calc.gross_minor;
        sum_t += calc.tax_minor;
        sum_d += calc.deduction_minor;
        sum_n += calc.net_minor;

        db.conn()
            .execute(
                "INSERT INTO payroll_items (id, run_id, employee_id, base_minor, overtime_minor, bonus_minor, gross_minor, tax_minor, deduction_minor, net_minor, currency, tax_rate_bps)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
                params![
                    new_id("pi"),
                    run_id,
                    emp_id,
                    calc.base_minor,
                    calc.overtime_minor,
                    calc.bonus_minor,
                    calc.gross_minor,
                    calc.tax_minor,
                    calc.deduction_minor,
                    calc.net_minor,
                    calc.currency.as_code(),
                    calc.tax_rate_bps
                ],
            )
            .map_err(db_err)?;
    }

    db.conn()
        .execute(
            "UPDATE payroll_runs SET gross_minor=?1, tax_minor=?2, deduction_minor=?3, net_minor=?4 WHERE id=?5",
            params![sum_g, sum_t, sum_d, sum_n, run_id],
        )
        .map_err(db_err)?;

    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "CREATE_PAYROLL_RUN",
            "payroll_run",
            &run_id,
            format!("Created draft payroll run '{period_label}'"),
        ),
    )?;
    Ok(run_id)
}

pub fn move_application_stage(
    db: &Database,
    actor_role: Role,
    application_id: &str,
    stage: ApplicationStage,
) -> Result<()> {
    require(actor_role, Action::ManageRecruiting)?;
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "UPDATE applications SET stage = ?1, updated_at = ?2 WHERE id = ?3",
            params![stage.as_db(), now, application_id],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "MOVE_CANDIDATE",
            "application",
            application_id,
            format!("Moved application {application_id} to {}", stage.label()),
        ),
    )
}

pub fn convert_candidate_to_employee(
    db: &Database,
    actor_role: Role,
    application_id: &str,
) -> Result<String> {
    require(actor_role, Action::ManageRecruiting)?;
    require(actor_role, Action::EditEmployee)?;

    let (full_name, email, job_title, dept_id, loc_id, band_min): (String, String, String, String, String, i64) = db
        .conn()
        .query_row(
            "SELECT c.full_name, c.email, j.title, j.department_id, j.location_id, j.band_min_minor
             FROM applications a
             JOIN candidates c ON c.id = a.candidate_id
             JOIN job_postings j ON j.id = a.job_id
             WHERE a.id = ?1",
            [application_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .map_err(db_err)?;

    let mut parts = full_name.split_whitespace();
    let first = parts.next().unwrap_or("New").to_string();
    let last = parts.collect::<Vec<_>>().join(" ");
    let last = if last.is_empty() { "Hire".to_string() } else { last };

    let emp_id = create_employee(
        db,
        actor_role,
        &NewEmployeeInput {
            first_name: first,
            last_name: last,
            email,
            phone: String::new(),
            department_id: dept_id,
            location_id: loc_id,
            job_title,
            manager_id: None,
            employment_type: EmploymentType::FullTime,
            hire_date: Utc::now().format("%Y-%m-%d").to_string(),
            salary_minor: band_min,
            currency: Currency::USD,
        },
    )?;

    move_application_stage(db, actor_role, application_id, ApplicationStage::Hired)?;
    Ok(emp_id)
}

pub fn update_goal_progress(
    db: &Database,
    actor_role: Role,
    goal_id: &str,
    progress_pct: i64,
) -> Result<()> {
    require(actor_role, Action::ManagePerformance)?;
    let clamped = progress_pct.clamp(0, 100);
    let status = if clamped >= 100 {
        "completed"
    } else if clamped >= 65 {
        "on_track"
    } else if clamped >= 40 {
        "at_risk"
    } else {
        "behind"
    };
    db.conn()
        .execute(
            "UPDATE goals SET progress_pct = ?1, status = ?2 WHERE id = ?3",
            params![clamped, status, goal_id],
        )
        .map_err(db_err)?;
    Ok(())
}

pub fn acknowledge_policy(
    db: &Database,
    actor_role: Role,
    document_id: &str,
    employee_id: &str,
) -> Result<()> {
    require(actor_role, Action::ViewDirectory)?;
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "INSERT OR REPLACE INTO policy_acknowledgments (document_id, employee_id, acked_at)
             VALUES (?1, ?2, ?3)",
            params![document_id, employee_id, now],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            employee_id,
            actor_role,
            "ACK_POLICY",
            "document",
            document_id,
            format!("Policy {document_id} acknowledged by {employee_id}"),
        ),
    )
}

pub fn return_asset(
    db: &Database,
    actor_role: Role,
    asset_id: &str,
    condition_in: &str,
) -> Result<()> {
    require(actor_role, Action::ManageAssets)?;
    db.conn()
        .execute(
            "UPDATE assets SET status = 'available', assigned_to_id = NULL, condition_note = ?1 WHERE id = ?2",
            params![condition_in, asset_id],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "RETURN_ASSET",
            "asset",
            asset_id,
            format!("Returned asset {asset_id} in condition '{condition_in}'"),
        ),
    )
}

pub fn create_announcement(
    db: &Database,
    actor_role: Role,
    title: &str,
    body: &str,
    author: &str,
) -> Result<String> {
    require(actor_role, Action::ManageAnnouncements)?;
    let id = new_id("ann");
    let now = Utc::now().to_rfc3339();
    db.conn()
        .execute(
            "INSERT INTO announcements (id, title, body, author, pinned, created_at)
             VALUES (?1,?2,?3,?4,0,?5)",
            params![id, title.trim(), body.trim(), author.trim(), now],
        )
        .map_err(db_err)?;
    append_audit(
        db,
        &NewAuditEntry::new(
            "local-user",
            actor_role,
            "CREATE_ANNOUNCEMENT",
            "announcement",
            &id,
            format!("Published announcement '{}'", title.trim()),
        ),
    )?;
    Ok(id)
}

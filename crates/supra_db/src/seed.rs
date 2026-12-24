use rusqlite::params;
use supra_core::{Result, SupraError};

use crate::pool::Database;

/// Idempotently seed realistic, deterministic demo data across all 12 HR modules.
pub fn seed_demo(db: &Database) -> Result<()> {
    let conn = db.conn();
    let existing: i64 = conn
        .query_row("SELECT COUNT(*) FROM employees", [], |row| row.get(0))
        .map_err(|e| SupraError::Database(e.to_string()))?;
    if existing > 0 {
        return Ok(());
    }

    let now = "2026-12-24T09:00:00Z";

    // Roles
    for (id, name, desc) in [
        ("admin", "Admin", "Full system access including backup and settings"),
        ("hr_manager", "HR Manager", "Manage people, recruiting, docs, leave, and reviews"),
        ("payroll_lead", "Payroll Lead", "Manage compensation, pay runs, and bank exports"),
        ("manager", "Manager", "Approve team leave, attendance, and reviews"),
        ("read_only", "Read-Only", "View directory without mutation permissions"),
    ] {
        conn.execute(
            "INSERT OR IGNORE INTO roles (id, name, description) VALUES (?1, ?2, ?3)",
            params![id, name, desc],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Settings
    for (k, v) in [
        ("org_name", "Supra Labs Inc."),
        ("default_currency", "USD"),
        ("fiscal_year_start", "01-01"),
        ("tax_template_note", "Configurable flat-rate template (not legal filing)"),
    ] {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)",
            params![k, v, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Departments
    for (id, name, code, color, head) in [
        ("dept-exec", "Executive", "EXEC", "#6366F1", "emp-001"),
        ("dept-eng", "Engineering", "ENG", "#2563EB", "emp-002"),
        ("dept-prod", "Product & Design", "PROD", "#8B5CF6", "emp-003"),
        ("dept-people", "People & Ops", "OPS", "#10B981", "emp-004"),
        ("dept-fin", "Finance & Legal", "FIN", "#F59E0B", "emp-005"),
    ] {
        conn.execute(
            "INSERT INTO departments (id, name, code, color_hex, head_id, archived, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
            params![id, name, code, color, head, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Locations
    for (id, name, country, tz) in [
        ("loc-hq", "Austin HQ", "US", "America/Chicago"),
        ("loc-ldn", "London Hub", "UK", "Europe/London"),
        ("loc-rem", "Remote Global", "Remote", "UTC"),
    ] {
        conn.execute(
            "INSERT INTO locations (id, name, country, timezone, archived) VALUES (?1, ?2, ?3, ?4, 0)",
            params![id, name, country, tz],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Employees (salary in integer cents!)
    #[allow(clippy::type_complexity)]
    let employees: &[(&str, &str, &str, &str, &str, &str, &str, &str, &str, Option<&str>, &str, &str, &str, Option<&str>, i64)] = &[
        ("emp-001", "SH-001", "Elena", "Vance", "elena.vance@supralabs.io", "+1-512-555-0101", "dept-exec", "loc-hq", "Chief Executive Officer", None, "full_time", "active", "2022-01-10", None, 26_000_000),
        ("emp-002", "SH-002", "Marcus", "Chen", "marcus.chen@supralabs.io", "+1-512-555-0102", "dept-eng", "loc-hq", "VP of Engineering", Some("emp-001"), "full_time", "active", "2022-03-14", None, 21_500_000),
        ("emp-003", "SH-003", "Nadia", "Al-Mansoor", "nadia.mansoor@supralabs.io", "+44-20-7946-0103", "dept-prod", "loc-ldn", "Head of Product", Some("emp-001"), "full_time", "active", "2022-06-01", None, 19_000_000),
        ("emp-004", "SH-004", "Priya", "Nair", "priya.nair@supralabs.io", "+1-512-555-0104", "dept-people", "loc-hq", "Director of People Ops", Some("emp-001"), "full_time", "active", "2022-08-22", None, 16_500_000),
        ("emp-005", "SH-005", "David", "Okafor", "david.okafor@supralabs.io", "+44-20-7946-0105", "dept-fin", "loc-ldn", "Finance & Payroll Lead", Some("emp-001"), "full_time", "active", "2023-01-09", None, 17_200_000),
        ("emp-006", "SH-006", "Sofia", "Reyes", "sofia.reyes@supralabs.io", "+1-512-555-0106", "dept-eng", "loc-rem", "Staff Rust Engineer", Some("emp-002"), "full_time", "active", "2023-05-15", None, 18_000_000),
        ("emp-007", "SH-007", "Liam", "O'Connor", "liam.oconnor@supralabs.io", "+44-20-7946-0107", "dept-eng", "loc-ldn", "Senior Systems Engineer", Some("emp-002"), "full_time", "on_leave", "2023-09-04", None, 15_500_000),
        ("emp-008", "SH-008", "Hana", "Sato", "hana.sato@supralabs.io", "+1-512-555-0108", "dept-prod", "loc-rem", "Staff Product Designer", Some("emp-003"), "full_time", "active", "2024-02-12", None, 14_800_000),
        ("emp-009", "SH-009", "Tariq", "Hassan", "tariq.hassan@supralabs.io", "+1-512-555-0109", "dept-eng", "loc-rem", "Backend Engineer", Some("emp-002"), "full_time", "onboarding", "2026-11-16", Some("2027-02-16"), 13_000_000),
        ("emp-010", "SH-010", "Claire", "Dubois", "claire.dubois@supralabs.io", "+44-20-7946-0110", "dept-people", "loc-ldn", "People Partner", Some("emp-004"), "full_time", "active", "2024-07-01", None, 10_500_000),
    ];

    for e in employees {
        conn.execute(
            "INSERT INTO employees (
                id, employee_number, first_name, last_name, email, phone,
                department_id, location_id, job_title, manager_id, employment_type,
                status, hire_date, probation_end, salary_minor, currency,
                pay_frequency, tax_code, archived, created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,'USD','monthly','STD',0,?16,?16)",
            params![e.0, e.1, e.2, e.3, e.4, e.5, e.6, e.7, e.8, e.9, e.10, e.11, e.12, e.13, e.14, now],
        )
        .map_err(|err| SupraError::Database(err.to_string()))?;

        conn.execute(
            "INSERT INTO compensation_history (id, employee_id, effective_date, salary_minor, currency, reason, created_by, created_at)
             VALUES (?1, ?2, ?3, ?4, 'USD', 'Initial Offer', 'admin', ?5)",
            params![format!("comp-{}", e.0), e.0, e.12, e.14, now],
        )
        .map_err(|err| SupraError::Database(err.to_string()))?;
    }

    // Checklist template & tasks
    conn.execute(
        "INSERT INTO checklist_templates (id, name, kind, created_at) VALUES ('tpl-onb', 'Standard Engineering Onboarding', 'onboarding', ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    for (id, emp, title, kind, owner, due, done, fpay, asset) in [
        ("tsk-1", "emp-009", "Provision laptop & security key", "onboarding", "IT / Ops", "2026-11-18", 1, 0, 1),
        ("tsk-2", "emp-009", "Complete employee handbook acknowledgment", "onboarding", "People Ops", "2026-11-20", 1, 0, 0),
        ("tsk-3", "emp-009", "Set 90-day engineering OKRs", "onboarding", "Manager", "2026-12-01", 0, 0, 0),
        ("tsk-4", "emp-009", "Security & privacy orientation", "onboarding", "Admin", "2026-12-10", 0, 0, 0),
        ("tsk-5", "emp-007", "Exit handoff checklist template", "offboarding", "People Ops", "2027-01-15", 0, 0, 0),
    ] {
        conn.execute(
            "INSERT INTO employee_tasks (id, employee_id, template_id, title, kind, owner_role, due_date, completed, notes, final_pay_ready, asset_returned)
             VALUES (?1, ?2, 'tpl-onb', ?3, ?4, ?5, ?6, ?7, '', ?8, ?9)",
            params![id, emp, title, kind, owner, due, done, fpay, asset],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Shifts & attendance
    conn.execute(
        "INSERT INTO shifts (id, name, start_hhmm, end_hhmm, break_minutes, grace_minutes)
         VALUES ('shift-std', 'Standard Day (09:00–17:30)', '09:00', '17:30', 30, 10)",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;
    conn.execute(
        "INSERT INTO shifts (id, name, start_hhmm, end_hhmm, break_minutes, grace_minutes)
         VALUES ('shift-flx', 'Flexible Core (10:00–18:30)', '10:00', '18:30', 30, 15)",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    for (id, emp, date, cin, cout, mins, ot, late, rc) in [
        ("att-1", "emp-002", "2026-12-23", "08:55", Some("17:40"), 495, 15, 0, ""),
        ("att-2", "emp-006", "2026-12-23", "09:02", Some("18:05"), 513, 33, 0, ""),
        ("att-3", "emp-008", "2026-12-23", "09:24", Some("17:50"), 476, 0, 1, "TRAFFIC"),
        ("att-4", "emp-009", "2026-12-23", "09:00", Some("17:30"), 480, 0, 0, ""),
        ("att-5", "emp-004", "2026-12-24", "08:50", None, 0, 0, 0, ""),
    ] {
        conn.execute(
            "INSERT INTO attendance_logs (id, employee_id, work_date, shift_id, clock_in, clock_out, worked_minutes, overtime_minutes, late_flag, reason_code, note)
             VALUES (?1, ?2, ?3, 'shift-std', ?4, ?5, ?6, ?7, ?8, ?9, '')",
            params![id, emp, date, cin, cout, mins, ot, late, rc],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Leave types, policies, balances, requests
    for (id, code, name, paid, color) in [
        ("lt-pto", "PTO", "Paid Time Off", 1, "#10B981"),
        ("lt-sick", "SICK", "Sick Leave", 1, "#F59E0B"),
        ("lt-unpaid", "UNP", "Unpaid Leave", 0, "#64748B"),
    ] {
        conn.execute(
            "INSERT INTO leave_types (id, code, name, paid, color_hex) VALUES (?1,?2,?3,?4,?5)",
            params![id, code, name, paid, color],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    conn.execute(
        "INSERT INTO leave_policies (id, leave_type_id, name, accrual_minutes_monthly, carryover_cap_minutes, max_balance_minutes, requires_approval)
         VALUES ('lp-pto', 'lt-pto', 'Standard Annual PTO (20d/yr)', 800, 2400, 12000, 1)",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;
    conn.execute(
        "INSERT INTO leave_policies (id, leave_type_id, name, accrual_minutes_monthly, carryover_cap_minutes, max_balance_minutes, requires_approval)
         VALUES ('lp-sick', 'lt-sick', 'Wellness & Sick (10d/yr)', 400, 960, 4800, 0)",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    for (i, emp) in ["emp-002", "emp-003", "emp-006", "emp-007", "emp-008"].iter().enumerate() {
        conn.execute(
            "INSERT INTO leave_balances (id, employee_id, leave_type_id, year, accrued_minutes, used_minutes, carryover_minutes)
             VALUES (?1, ?2, 'lt-pto', 2026, 9600, ?3, 1440)",
            params![format!("lb-{i}"), emp, (i as i64 + 1) * 480],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    for (id, emp, lt, s, e, mins, st, reason) in [
        ("lr-1", "emp-007", "lt-pto", "2026-12-21", "2026-12-28", 2400, "approved", "Winter family travel"),
        ("lr-2", "emp-006", "lt-pto", "2026-12-29", "2026-12-31", 1440, "pending", "Year-end rest"),
        ("lr-3", "emp-008", "lt-sick", "2026-12-29", "2026-12-30", 960, "pending", "Medical appointment"),
        ("lr-4", "emp-003", "lt-pto", "2027-01-04", "2027-01-06", 1440, "pending", "Short break"),
    ] {
        conn.execute(
            "INSERT INTO leave_requests (id, employee_id, leave_type_id, start_date, end_date, minutes, status, reason, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![id, emp, lt, s, e, mins, st, reason, now],
        )
        .map_err(|err| SupraError::Database(err.to_string()))?;
    }

    // Payroll run (November 2026 locked + December 2026 draft)
    conn.execute(
        "INSERT INTO payroll_runs (id, period_label, period_start, period_end, pay_date, status, currency, gross_minor, tax_minor, deduction_minor, net_minor, template_note, created_at, updated_at)
         VALUES ('pr-2026-11', 'November 2026', '2026-11-01', '2026-11-30', '2026-11-28', 'paid', 'USD', 14250000, 2565000, 400000, 11285000, 'Configurable tax template (18.00% flat — not legal filing)', ?1, ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    conn.execute(
        "INSERT INTO payroll_runs (id, period_label, period_start, period_end, pay_date, status, currency, gross_minor, tax_minor, deduction_minor, net_minor, template_note, created_at, updated_at)
         VALUES ('pr-2026-12', 'December 2026', '2026-12-01', '2026-12-31', '2026-12-30', 'review', 'USD', 0, 0, 0, 0, 'Configurable tax template (18.00% flat — not legal filing)', ?1, ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    let mut sum_g = 0_i64;
    let mut sum_t = 0_i64;
    let mut sum_d = 0_i64;
    let mut sum_n = 0_i64;
    for e in employees {
        let calc = supra_core::payroll::compute_payroll_item(&supra_core::payroll::PayrollCalcInput {
            annual_salary_minor: e.14,
            pay_periods_per_year: 12,
            overtime_minor: 0,
            bonus_minor: 0,
            deduction_minor: 25_000,
            tax_rate_bps: 1800,
            currency: supra_core::Currency::USD,
        })?;
        sum_g += calc.gross_minor;
        sum_t += calc.tax_minor;
        sum_d += calc.deduction_minor;
        sum_n += calc.net_minor;

        conn.execute(
            "INSERT INTO payroll_items (id, run_id, employee_id, base_minor, overtime_minor, bonus_minor, gross_minor, tax_minor, deduction_minor, net_minor, currency, tax_rate_bps)
             VALUES (?1, 'pr-2026-12', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'USD', ?10)",
            params![
                format!("pi-dec-{}", e.0),
                e.0,
                calc.base_minor,
                calc.overtime_minor,
                calc.bonus_minor,
                calc.gross_minor,
                calc.tax_minor,
                calc.deduction_minor,
                calc.net_minor,
                calc.tax_rate_bps
            ],
        )
        .map_err(|err| SupraError::Database(err.to_string()))?;
    }
    conn.execute(
        "UPDATE payroll_runs SET gross_minor=?1, tax_minor=?2, deduction_minor=?3, net_minor=?4 WHERE id='pr-2026-12'",
        params![sum_g, sum_t, sum_d, sum_n],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    // Recruiting (ATS)
    for (id, title, dept, loc, st, hc, bmin, bmax) in [
        ("job-1", "Senior GPUI / Rust Engineer", "dept-eng", "loc-rem", "open", 2, 15_000_000, 19_000_000),
        ("job-2", "Product Designer (Desktop)", "dept-prod", "loc-ldn", "open", 1, 12_000_000, 15_500_000),
        ("job-3", "People Operations Specialist", "dept-people", "loc-hq", "open", 1, 8_500_000, 11_000_000),
    ] {
        conn.execute(
            "INSERT INTO job_postings (id, title, department_id, location_id, status, headcount, band_min_minor, band_max_minor, currency, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'USD',?9)",
            params![id, title, dept, loc, st, hc, bmin, bmax, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    for (cid, aid, jid, cname, email, src, stage, rating, note) in [
        ("cand-1", "app-1", "job-1", "Maya Lin", "maya.lin@example.com", "Referral", "offer", Some(5), "Strong Rust concurrency background"),
        ("cand-2", "app-2", "job-1", "Jonas Berg", "jonas.berg@example.com", "GitHub", "interview", Some(4), "Great GPU rendering portfolio"),
        ("cand-3", "app-3", "job-2", "Amira Farid", "amira.farid@example.com", "LinkedIn", "screening", Some(4), "Crisp desktop design systems"),
        ("cand-4", "app-4", "job-3", "Lucas Meyer", "lucas.meyer@example.com", "Direct", "applied", None, "HRIS rollout experience"),
    ] {
        conn.execute(
            "INSERT INTO candidates (id, full_name, email, phone, source, created_at) VALUES (?1,?2,?3,'',?4,?5)",
            params![cid, cname, email, src, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO applications (id, job_id, candidate_id, stage, rating, notes, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![aid, jid, cid, stage, rating, note, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Performance & OKRs
    conn.execute(
        "INSERT INTO review_cycles (id, name, start_date, end_date, status) VALUES ('rc-2026-h2', '2026 H2 Performance Review', '2026-10-01', '2026-12-31', 'active')",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    for (id, emp, rev, sr, mr, st, sum) in [
        ("rev-1", "emp-006", "emp-002", Some(5), Some(5), "completed", "Shipped WAL worker pool and exact payroll math"),
        ("rev-2", "emp-008", "emp-003", Some(4), None, "self_submitted", "Delivered design tokens and dark theme"),
        ("rev-3", "emp-010", "emp-004", Some(4), Some(4), "completed", "Streamlined onboarding SLA to 3 days"),
    ] {
        conn.execute(
            "INSERT INTO performance_reviews (id, cycle_id, employee_id, reviewer_id, self_rating, manager_rating, status, summary, updated_at)
             VALUES (?1,'rc-2026-h2',?2,?3,?4,?5,?6,?7,?8)",
            params![id, emp, rev, sr, mr, st, sum, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    for (id, emp, title, desc, pct, due, st) in [
        ("goal-1", "emp-002", "Zero UI-thread stalls under 50k rows", "All SQLite & CSV ops offloaded to worker", 85, "2026-12-31", "on_track"),
        ("goal-2", "emp-004", "100% policy acknowledgment coverage", "Close handbook sign-offs before EOY", 70, "2026-12-31", "at_risk"),
        ("goal-3", "emp-005", "Automate bank CSV & PDF payslip pack", "Cut monthly payroll close time by 40%", 95, "2026-12-28", "on_track"),
    ] {
        conn.execute(
            "INSERT INTO goals (id, employee_id, title, description, progress_pct, due_date, status) VALUES (?1,?2,?3,?4,?5,?6,?7)",
            params![id, emp, title, desc, pct, due, st],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    conn.execute(
        "INSERT INTO one_on_ones (id, employee_id, manager_id, meeting_date, notes, action_items)
         VALUES ('oo-1', 'emp-006', 'emp-002', '2026-12-18', 'Discussed Windows CI artifacts and memory footprint.', 'Finalize clippy clean pass before release')",
        [],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    // Documents & Policies
    for (id, title, cat, emp, fname, exp, req, ver) in [
        ("doc-1", "Employee Handbook 2026", "handbook", None, Some("handbook_2026.pdf"), Some("2027-12-31"), 1, "2.1"),
        ("doc-2", "Remote Work & Security Policy", "policy", None, Some("security_policy.pdf"), Some("2027-01-15"), 1, "1.4"),
        ("doc-3", "UK Work Permit — Liam O'Connor", "id_doc", Some("emp-007"), Some("liam_permit.pdf"), Some("2027-01-20"), 0, "1.0"),
        ("doc-4", "Executive Compensation Charter", "policy", None, Some("comp_charter.pdf"), None, 0, "1.0"),
    ] {
        conn.execute(
            "INSERT INTO documents (id, title, category, employee_id, file_name, expires_on, requires_ack, version_tag, archived, created_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,0,?9)",
            params![id, title, cat, emp, fname, exp, req, ver, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }
    conn.execute(
        "INSERT INTO policy_acknowledgments (document_id, employee_id, acked_at) VALUES ('doc-1', 'emp-001', ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;
    conn.execute(
        "INSERT INTO policy_acknowledgments (document_id, employee_id, acked_at) VALUES ('doc-1', 'emp-002', ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    // Assets
    for (id, tag, name, cat, serial, pdate, war, val, st, cond, emp) in [
        ("ast-1", "SUP-L01", "MacBook Pro 16 M3 Max", "Laptop", "C02ZN1ABMD6R", "2024-03-01", Some("2027-03-01"), 349_900, "assigned", "Excellent", Some("emp-002")),
        ("ast-2", "SUP-L02", "ThinkPad X1 Carbon Gen 12", "Laptop", "PF4X9821", "2025-01-15", Some("2028-01-15"), 219_900, "assigned", "Good", Some("emp-006")),
        ("ast-3", "SUP-M01", "Dell UltraSharp 32 4K", "Monitor", "CN0M9X21", "2024-06-10", Some("2027-06-10"), 89_900, "assigned", "Good", Some("emp-008")),
        ("ast-4", "SUP-L03", "ThinkPad P16 Workstation", "Laptop", "PF5T1140", "2026-08-01", Some("2029-08-01"), 289_900, "available", "New", None),
    ] {
        conn.execute(
            "INSERT INTO assets (id, asset_tag, name, category, serial_number, purchase_date, warranty_end, value_minor, currency, status, condition_note, assigned_to_id, archived)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'USD',?9,?10,?11,0)",
            params![id, tag, name, cat, serial, pdate, war, val, st, cond, emp],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Announcements
    for (id, title, body, author, pinned) in [
        ("ann-1", "Welcome to Supra HRM v0.1", "Local-first HRIS powered by GPUI and SQLite WAL mode. Press Ctrl+K anytime to search employees or run actions.", "Elena Vance", 1),
        ("ann-2", "December 2026 Payroll Review", "December pay run is currently in Review. Please verify attendance exceptions before Friday.", "David Okafor", 0),
        ("ann-3", "Annual Security Policy Sign-Off", "All employees should acknowledge the updated Remote Work & Security Policy (v1.4) by January 15.", "Priya Nair", 0),
    ] {
        conn.execute(
            "INSERT INTO announcements (id, title, body, author, pinned, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
            params![id, title, body, author, pinned, now],
        )
        .map_err(|e| SupraError::Database(e.to_string()))?;
    }

    // Initial audit log entry
    conn.execute(
        "INSERT INTO audit_logs (actor_id, actor_role, action, entity_type, entity_id, summary, created_at)
         VALUES ('system', 'Admin', 'SEED_DEMO', 'database', 'supra.db', 'Initialized deterministic demo dataset across 12 HR modules', ?1)",
        [now],
    )
    .map_err(|e| SupraError::Database(e.to_string()))?;

    Ok(())
}

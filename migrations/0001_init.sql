-- Supra HRM Initial Schema (Migration 0001)
-- Enforces foreign keys, CHECK constraints, ISO-8601 UTC timestamps,
-- integer minor-unit money columns (no REAL/FLOAT for currency!), and soft deletes.

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL
);

-- ============================================================================
-- 1. Auth & Audit
-- ============================================================================
CREATE TABLE IF NOT EXISTS roles (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    description TEXT NOT NULL DEFAULT ''
);

CREATE TABLE IF NOT EXISTS users (
    id            TEXT PRIMARY KEY,
    email         TEXT NOT NULL UNIQUE,
    display_name  TEXT NOT NULL,
    role_id       TEXT NOT NULL REFERENCES roles(id),
    pass_hash     TEXT,
    active        INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS locks_or_sessions (
    id          TEXT PRIMARY KEY,
    user_id     TEXT REFERENCES users(id) ON DELETE CASCADE,
    pin_hash    TEXT,
    locked      INTEGER NOT NULL DEFAULT 0 CHECK (locked IN (0, 1)),
    updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_logs (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    actor_id      TEXT NOT NULL,
    actor_role    TEXT NOT NULL,
    action        TEXT NOT NULL,
    entity_type   TEXT NOT NULL,
    entity_id     TEXT NOT NULL,
    before_json   TEXT,
    after_json    TEXT,
    summary       TEXT NOT NULL,
    created_at    TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_audit_created ON audit_logs(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_entity  ON audit_logs(entity_type, entity_id);

-- ============================================================================
-- 2. Org & People
-- ============================================================================
CREATE TABLE IF NOT EXISTS departments (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    code        TEXT NOT NULL UNIQUE,
    color_hex   TEXT NOT NULL DEFAULT '#3B82F6',
    head_id     TEXT,
    archived    INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS locations (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    country     TEXT NOT NULL,
    timezone    TEXT NOT NULL DEFAULT 'UTC',
    archived    INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
);

CREATE TABLE IF NOT EXISTS job_titles (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL,
    department_id   TEXT REFERENCES departments(id),
    band_code       TEXT NOT NULL DEFAULT 'L1',
    min_minor       INTEGER NOT NULL DEFAULT 0 CHECK (min_minor >= 0),
    max_minor       INTEGER NOT NULL DEFAULT 0 CHECK (max_minor >= min_minor),
    currency        TEXT NOT NULL DEFAULT 'USD'
);

CREATE TABLE IF NOT EXISTS employees (
    id                TEXT PRIMARY KEY,
    employee_number   TEXT NOT NULL UNIQUE,
    first_name        TEXT NOT NULL,
    last_name         TEXT NOT NULL,
    email             TEXT NOT NULL UNIQUE,
    phone             TEXT NOT NULL DEFAULT '',
    department_id     TEXT NOT NULL REFERENCES departments(id),
    location_id       TEXT NOT NULL REFERENCES locations(id),
    job_title         TEXT NOT NULL,
    manager_id        TEXT REFERENCES employees(id) ON DELETE SET NULL,
    employment_type   TEXT NOT NULL CHECK (employment_type IN ('full_time','part_time','contractor','intern')),
    status            TEXT NOT NULL CHECK (status IN ('active','onboarding','on_leave','offboarding','terminated')),
    hire_date         TEXT NOT NULL,
    probation_end     TEXT,
    termination_date  TEXT,
    salary_minor      INTEGER NOT NULL DEFAULT 0 CHECK (salary_minor >= 0),
    currency          TEXT NOT NULL DEFAULT 'USD',
    pay_frequency     TEXT NOT NULL DEFAULT 'monthly' CHECK (pay_frequency IN ('weekly','biweekly','semi_monthly','monthly','annual')),
    tax_code          TEXT NOT NULL DEFAULT 'STD',
    archived          INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_employees_dept    ON employees(department_id);
CREATE INDEX IF NOT EXISTS idx_employees_manager ON employees(manager_id);
CREATE INDEX IF NOT EXISTS idx_employees_status  ON employees(status);

CREATE TABLE IF NOT EXISTS compensation_history (
    id              TEXT PRIMARY KEY,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    effective_date  TEXT NOT NULL,
    salary_minor    INTEGER NOT NULL CHECK (salary_minor >= 0),
    currency        TEXT NOT NULL DEFAULT 'USD',
    reason          TEXT NOT NULL,
    created_by      TEXT NOT NULL,
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_comp_emp ON compensation_history(employee_id, effective_date DESC);

CREATE TABLE IF NOT EXISTS custom_field_defs (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    field_type  TEXT NOT NULL CHECK (field_type IN ('text','number','date','select')),
    options_json TEXT
);

CREATE TABLE IF NOT EXISTS custom_field_values (
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    field_id    TEXT NOT NULL REFERENCES custom_field_defs(id) ON DELETE CASCADE,
    value_text  TEXT NOT NULL,
    PRIMARY KEY (employee_id, field_id)
);

-- ============================================================================
-- 3. Lifecycle & Assets
-- ============================================================================
CREATE TABLE IF NOT EXISTS checklist_templates (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    kind        TEXT NOT NULL CHECK (kind IN ('onboarding','offboarding')),
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS checklist_items (
    id           TEXT PRIMARY KEY,
    template_id  TEXT NOT NULL REFERENCES checklist_templates(id) ON DELETE CASCADE,
    title        TEXT NOT NULL,
    owner_role   TEXT NOT NULL,
    due_offset_days INTEGER NOT NULL DEFAULT 0,
    sort_order   INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS employee_tasks (
    id              TEXT PRIMARY KEY,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    template_id     TEXT REFERENCES checklist_templates(id) ON DELETE SET NULL,
    title           TEXT NOT NULL,
    kind            TEXT NOT NULL CHECK (kind IN ('onboarding','offboarding')),
    owner_role      TEXT NOT NULL,
    due_date        TEXT NOT NULL,
    completed       INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    notes           TEXT NOT NULL DEFAULT '',
    final_pay_ready INTEGER NOT NULL DEFAULT 0 CHECK (final_pay_ready IN (0, 1)),
    asset_returned  INTEGER NOT NULL DEFAULT 0 CHECK (asset_returned IN (0, 1)),
    completed_at    TEXT
);
CREATE INDEX IF NOT EXISTS idx_emp_tasks_emp ON employee_tasks(employee_id);

CREATE TABLE IF NOT EXISTS assets (
    id              TEXT PRIMARY KEY,
    asset_tag       TEXT NOT NULL UNIQUE,
    name            TEXT NOT NULL,
    category        TEXT NOT NULL,
    serial_number   TEXT NOT NULL UNIQUE,
    purchase_date   TEXT NOT NULL,
    warranty_end    TEXT,
    value_minor     INTEGER NOT NULL DEFAULT 0 CHECK (value_minor >= 0),
    currency        TEXT NOT NULL DEFAULT 'USD',
    status          TEXT NOT NULL CHECK (status IN ('available','assigned','maintenance','retired')),
    condition_note  TEXT NOT NULL DEFAULT 'Good',
    assigned_to_id  TEXT REFERENCES employees(id) ON DELETE SET NULL,
    archived        INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1))
);
CREATE INDEX IF NOT EXISTS idx_assets_assigned ON assets(assigned_to_id);

CREATE TABLE IF NOT EXISTS asset_assignments (
    id            TEXT PRIMARY KEY,
    asset_id      TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
    employee_id   TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    assigned_at   TEXT NOT NULL,
    returned_at   TEXT,
    condition_out TEXT NOT NULL DEFAULT 'Good',
    condition_in  TEXT,
    notes         TEXT NOT NULL DEFAULT ''
);

-- ============================================================================
-- 4. Time & Leave
-- ============================================================================
CREATE TABLE IF NOT EXISTS holidays (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    date        TEXT NOT NULL UNIQUE,
    country     TEXT NOT NULL DEFAULT 'GLOBAL'
);

CREATE TABLE IF NOT EXISTS leave_types (
    id          TEXT PRIMARY KEY,
    code        TEXT NOT NULL UNIQUE,
    name        TEXT NOT NULL,
    paid        INTEGER NOT NULL DEFAULT 1 CHECK (paid IN (0, 1)),
    color_hex   TEXT NOT NULL DEFAULT '#10B981'
);

CREATE TABLE IF NOT EXISTS leave_policies (
    id                      TEXT PRIMARY KEY,
    leave_type_id           TEXT NOT NULL REFERENCES leave_types(id) ON DELETE CASCADE,
    name                    TEXT NOT NULL,
    accrual_minutes_monthly INTEGER NOT NULL CHECK (accrual_minutes_monthly >= 0),
    carryover_cap_minutes   INTEGER NOT NULL CHECK (carryover_cap_minutes >= 0),
    max_balance_minutes     INTEGER NOT NULL CHECK (max_balance_minutes >= 0),
    requires_approval       INTEGER NOT NULL DEFAULT 1 CHECK (requires_approval IN (0, 1))
);

CREATE TABLE IF NOT EXISTS leave_balances (
    id                  TEXT PRIMARY KEY,
    employee_id         TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    leave_type_id       TEXT NOT NULL REFERENCES leave_types(id) ON DELETE CASCADE,
    year                INTEGER NOT NULL,
    accrued_minutes     INTEGER NOT NULL DEFAULT 0,
    used_minutes        INTEGER NOT NULL DEFAULT 0,
    carryover_minutes   INTEGER NOT NULL DEFAULT 0,
    UNIQUE (employee_id, leave_type_id, year)
);

CREATE TABLE IF NOT EXISTS leave_requests (
    id              TEXT PRIMARY KEY,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    leave_type_id   TEXT NOT NULL REFERENCES leave_types(id) ON DELETE CASCADE,
    start_date      TEXT NOT NULL,
    end_date        TEXT NOT NULL,
    minutes         INTEGER NOT NULL CHECK (minutes > 0),
    status          TEXT NOT NULL CHECK (status IN ('pending','approved','rejected','cancelled')),
    reason          TEXT NOT NULL DEFAULT '',
    approver_id     TEXT REFERENCES employees(id) ON DELETE SET NULL,
    decided_at      TEXT,
    created_at      TEXT NOT NULL,
    CHECK (end_date >= start_date)
);
CREATE INDEX IF NOT EXISTS idx_leave_req_emp    ON leave_requests(employee_id);
CREATE INDEX IF NOT EXISTS idx_leave_req_status ON leave_requests(status);

CREATE TABLE IF NOT EXISTS shifts (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    start_hhmm      TEXT NOT NULL,
    end_hhmm        TEXT NOT NULL,
    break_minutes   INTEGER NOT NULL DEFAULT 60 CHECK (break_minutes >= 0),
    grace_minutes   INTEGER NOT NULL DEFAULT 10 CHECK (grace_minutes >= 0)
);

CREATE TABLE IF NOT EXISTS attendance_logs (
    id                TEXT PRIMARY KEY,
    employee_id       TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    work_date         TEXT NOT NULL,
    shift_id          TEXT REFERENCES shifts(id) ON DELETE SET NULL,
    clock_in          TEXT,
    clock_out         TEXT,
    worked_minutes    INTEGER NOT NULL DEFAULT 0 CHECK (worked_minutes >= 0),
    overtime_minutes  INTEGER NOT NULL DEFAULT 0 CHECK (overtime_minutes >= 0),
    late_flag         INTEGER NOT NULL DEFAULT 0 CHECK (late_flag IN (0, 1)),
    reason_code       TEXT NOT NULL DEFAULT '',
    note              TEXT NOT NULL DEFAULT '',
    UNIQUE (employee_id, work_date)
);
CREATE INDEX IF NOT EXISTS idx_attendance_date ON attendance_logs(work_date DESC);

-- ============================================================================
-- 5. Payroll & Benefits
-- ============================================================================
CREATE TABLE IF NOT EXISTS benefit_plans (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL UNIQUE,
    kind            TEXT NOT NULL CHECK (kind IN ('health','dental','vision','retirement','stipend')),
    employee_minor  INTEGER NOT NULL DEFAULT 0 CHECK (employee_minor >= 0),
    employer_minor  INTEGER NOT NULL DEFAULT 0 CHECK (employer_minor >= 0),
    currency        TEXT NOT NULL DEFAULT 'USD'
);

CREATE TABLE IF NOT EXISTS benefit_enrollments (
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    plan_id     TEXT NOT NULL REFERENCES benefit_plans(id) ON DELETE CASCADE,
    enrolled_at TEXT NOT NULL,
    PRIMARY KEY (employee_id, plan_id)
);

CREATE TABLE IF NOT EXISTS payroll_runs (
    id              TEXT PRIMARY KEY,
    period_label    TEXT NOT NULL,
    period_start    TEXT NOT NULL,
    period_end      TEXT NOT NULL,
    pay_date        TEXT NOT NULL,
    status          TEXT NOT NULL CHECK (status IN ('draft','review','locked','paid')),
    currency        TEXT NOT NULL DEFAULT 'USD',
    gross_minor     INTEGER NOT NULL DEFAULT 0 CHECK (gross_minor >= 0),
    tax_minor       INTEGER NOT NULL DEFAULT 0 CHECK (tax_minor >= 0),
    deduction_minor INTEGER NOT NULL DEFAULT 0 CHECK (deduction_minor >= 0),
    net_minor       INTEGER NOT NULL DEFAULT 0 CHECK (net_minor >= 0),
    template_note   TEXT NOT NULL DEFAULT 'Configurable tax template (not legal filing)',
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS payroll_items (
    id              TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES payroll_runs(id) ON DELETE CASCADE,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    base_minor      INTEGER NOT NULL CHECK (base_minor >= 0),
    overtime_minor  INTEGER NOT NULL DEFAULT 0 CHECK (overtime_minor >= 0),
    bonus_minor     INTEGER NOT NULL DEFAULT 0 CHECK (bonus_minor >= 0),
    gross_minor     INTEGER NOT NULL CHECK (gross_minor >= 0),
    tax_minor       INTEGER NOT NULL CHECK (tax_minor >= 0),
    deduction_minor INTEGER NOT NULL DEFAULT 0 CHECK (deduction_minor >= 0),
    net_minor       INTEGER NOT NULL CHECK (net_minor >= 0),
    currency        TEXT NOT NULL DEFAULT 'USD',
    tax_rate_bps    INTEGER NOT NULL DEFAULT 1500 CHECK (tax_rate_bps >= 0 AND tax_rate_bps <= 10000),
    UNIQUE (run_id, employee_id)
);

CREATE TABLE IF NOT EXISTS payroll_adjustments (
    id          TEXT PRIMARY KEY,
    item_id     TEXT NOT NULL REFERENCES payroll_items(id) ON DELETE CASCADE,
    label       TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    kind        TEXT NOT NULL CHECK (kind IN ('bonus','deduction','reimbursement')),
    created_at  TEXT NOT NULL
);

-- ============================================================================
-- 6. Recruiting (ATS)
-- ============================================================================
CREATE TABLE IF NOT EXISTS job_postings (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL,
    department_id   TEXT NOT NULL REFERENCES departments(id),
    location_id     TEXT NOT NULL REFERENCES locations(id),
    status          TEXT NOT NULL CHECK (status IN ('open','paused','closed')),
    headcount       INTEGER NOT NULL DEFAULT 1 CHECK (headcount >= 1),
    band_min_minor  INTEGER NOT NULL DEFAULT 0 CHECK (band_min_minor >= 0),
    band_max_minor  INTEGER NOT NULL DEFAULT 0 CHECK (band_max_minor >= band_min_minor),
    currency        TEXT NOT NULL DEFAULT 'USD',
    created_at      TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS candidates (
    id          TEXT PRIMARY KEY,
    full_name   TEXT NOT NULL,
    email       TEXT NOT NULL UNIQUE,
    phone       TEXT NOT NULL DEFAULT '',
    source      TEXT NOT NULL DEFAULT 'Direct',
    resume_hash TEXT,
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS applications (
    id              TEXT PRIMARY KEY,
    job_id          TEXT NOT NULL REFERENCES job_postings(id) ON DELETE CASCADE,
    candidate_id    TEXT NOT NULL REFERENCES candidates(id) ON DELETE CASCADE,
    stage           TEXT NOT NULL CHECK (stage IN ('applied','screening','interview','offer','hired','rejected')),
    rating          INTEGER CHECK (rating IS NULL OR (rating >= 1 AND rating <= 5)),
    notes           TEXT NOT NULL DEFAULT '',
    updated_at      TEXT NOT NULL,
    UNIQUE (job_id, candidate_id)
);

CREATE TABLE IF NOT EXISTS interviews (
    id              TEXT PRIMARY KEY,
    application_id  TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    interviewer_id  TEXT REFERENCES employees(id) ON DELETE SET NULL,
    scheduled_at    TEXT NOT NULL,
    kind            TEXT NOT NULL DEFAULT 'Technical',
    status          TEXT NOT NULL CHECK (status IN ('scheduled','completed','cancelled'))
);

CREATE TABLE IF NOT EXISTS scorecards (
    id              TEXT PRIMARY KEY,
    interview_id    TEXT NOT NULL REFERENCES interviews(id) ON DELETE CASCADE,
    overall_score   INTEGER NOT NULL CHECK (overall_score >= 1 AND overall_score <= 5),
    recommendation  TEXT NOT NULL CHECK (recommendation IN ('strong_hire','hire','mixed','no_hire')),
    summary         TEXT NOT NULL DEFAULT '',
    created_at      TEXT NOT NULL
);

-- ============================================================================
-- 7. Performance & OKRs
-- ============================================================================
CREATE TABLE IF NOT EXISTS review_cycles (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    start_date  TEXT NOT NULL,
    end_date    TEXT NOT NULL,
    status      TEXT NOT NULL CHECK (status IN ('planned','active','closed'))
);

CREATE TABLE IF NOT EXISTS performance_reviews (
    id              TEXT PRIMARY KEY,
    cycle_id        TEXT NOT NULL REFERENCES review_cycles(id) ON DELETE CASCADE,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    reviewer_id     TEXT REFERENCES employees(id) ON DELETE SET NULL,
    self_rating     INTEGER CHECK (self_rating IS NULL OR (self_rating >= 1 AND self_rating <= 5)),
    manager_rating  INTEGER CHECK (manager_rating IS NULL OR (manager_rating >= 1 AND manager_rating <= 5)),
    status          TEXT NOT NULL CHECK (status IN ('pending','self_submitted','completed')),
    summary         TEXT NOT NULL DEFAULT '',
    updated_at      TEXT NOT NULL,
    UNIQUE (cycle_id, employee_id)
);

CREATE TABLE IF NOT EXISTS goals (
    id              TEXT PRIMARY KEY,
    employee_id     TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    title           TEXT NOT NULL,
    description     TEXT NOT NULL DEFAULT '',
    progress_pct    INTEGER NOT NULL DEFAULT 0 CHECK (progress_pct >= 0 AND progress_pct <= 100),
    due_date        TEXT NOT NULL,
    status          TEXT NOT NULL CHECK (status IN ('on_track','at_risk','behind','completed'))
);

CREATE TABLE IF NOT EXISTS goal_checkins (
    id          TEXT PRIMARY KEY,
    goal_id     TEXT NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
    progress_pct INTEGER NOT NULL CHECK (progress_pct >= 0 AND progress_pct <= 100),
    note        TEXT NOT NULL DEFAULT '',
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS one_on_ones (
    id          TEXT PRIMARY KEY,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    manager_id  TEXT REFERENCES employees(id) ON DELETE SET NULL,
    meeting_date TEXT NOT NULL,
    notes       TEXT NOT NULL DEFAULT '',
    action_items TEXT NOT NULL DEFAULT ''
);

-- ============================================================================
-- 8. Comms, Documents & Settings
-- ============================================================================
CREATE TABLE IF NOT EXISTS documents (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL,
    category        TEXT NOT NULL CHECK (category IN ('policy','handbook','contract','id_doc','certificate','other')),
    employee_id     TEXT REFERENCES employees(id) ON DELETE CASCADE,
    blob_hash       TEXT,
    file_name       TEXT,
    expires_on      TEXT,
    requires_ack    INTEGER NOT NULL DEFAULT 0 CHECK (requires_ack IN (0, 1)),
    version_tag     TEXT NOT NULL DEFAULT '1.0',
    archived        INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    created_at      TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_docs_emp    ON documents(employee_id);
CREATE INDEX IF NOT EXISTS idx_docs_expiry ON documents(expires_on);

CREATE TABLE IF NOT EXISTS policy_acknowledgments (
    document_id TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    employee_id TEXT NOT NULL REFERENCES employees(id) ON DELETE CASCADE,
    acked_at    TEXT NOT NULL,
    PRIMARY KEY (document_id, employee_id)
);

CREATE TABLE IF NOT EXISTS announcements (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    body        TEXT NOT NULL,
    author      TEXT NOT NULL,
    pinned      INTEGER NOT NULL DEFAULT 0 CHECK (pinned IN (0, 1)),
    created_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

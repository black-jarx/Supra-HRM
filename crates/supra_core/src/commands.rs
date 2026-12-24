use crate::models::{AppSnapshot, ApplicationStage, LeaveStatus, NewEmployeeInput};
use crate::rbac::Role;

/// Typed commands sent from the GPUI main thread to the background SQLite/IO worker.
#[derive(Debug, Clone)]
pub enum DbCommand {
    LoadSnapshot,
    CreateEmployee {
        actor_role: Role,
        input: NewEmployeeInput,
    },
    ArchiveEmployee {
        actor_role: Role,
        employee_id: String,
    },
    ToggleTask {
        actor_role: Role,
        task_id: String,
        completed: bool,
    },
    ClockIn {
        actor_role: Role,
        employee_id: String,
        work_date: String,
        time_hhmm: String,
    },
    ClockOut {
        actor_role: Role,
        employee_id: String,
        work_date: String,
        time_hhmm: String,
    },
    CreateLeaveRequest {
        actor_role: Role,
        employee_id: String,
        leave_type_id: String,
        start_date: String,
        end_date: String,
        minutes: i64,
        reason: String,
    },
    DecideLeaveRequest {
        actor_role: Role,
        request_id: String,
        decision: LeaveStatus,
    },
    AdvancePayrollRun {
        actor_role: Role,
        run_id: String,
    },
    CreatePayrollRun {
        actor_role: Role,
        period_label: String,
        period_start: String,
        period_end: String,
        pay_date: String,
        tax_rate_bps: i64,
    },
    MoveApplicationStage {
        actor_role: Role,
        application_id: String,
        stage: ApplicationStage,
    },
    ConvertCandidateToEmployee {
        actor_role: Role,
        application_id: String,
    },
    UpdateGoalProgress {
        actor_role: Role,
        goal_id: String,
        progress_pct: i64,
    },
    AcknowledgePolicy {
        actor_role: Role,
        document_id: String,
        employee_id: String,
    },
    ReturnAsset {
        actor_role: Role,
        asset_id: String,
        condition_in: String,
    },
    CreateAnnouncement {
        actor_role: Role,
        title: String,
        body: String,
        author: String,
    },
    RunBackup {
        actor_role: Role,
        destination_path: String,
    },
    RecordAuditExport {
        actor_role: Role,
        export_kind: String,
        redacted: bool,
    },
}

/// Typed events returned from the background worker thread to the GPUI UI layer.
#[derive(Debug, Clone)]
pub enum DbEvent {
    SnapshotLoaded(Box<AppSnapshot>),
    MutationOk {
        message: String,
        snapshot: Box<AppSnapshot>,
    },
    BackupCompleted {
        path: String,
        integrity_ok: bool,
    },
    Error {
        message: String,
    },
}

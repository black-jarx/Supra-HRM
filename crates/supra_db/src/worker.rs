use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use supra_core::audit::NewAuditEntry;
use supra_core::commands::{DbCommand, DbEvent};
use supra_core::rbac::{require, Action};
use supra_core::Result;

use crate::backup::atomic_backup;
use crate::pool::Database;
use crate::repo;
use crate::seed::seed_demo;

/// Handle held by the GPUI UI layer to communicate with the dedicated SQLite worker thread.
pub struct WorkerHandle {
    tx: Sender<DbCommand>,
    rx: Receiver<DbEvent>,
}

impl WorkerHandle {
    pub fn send(&self, cmd: DbCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn try_recv(&self) -> Option<DbEvent> {
        self.rx.try_recv().ok()
    }

    pub fn drain_events(&self) -> Vec<DbEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

/// Spawn a dedicated background OS thread owning the SQLite connection so the UI never blocks.
pub fn spawn_worker(db_path: PathBuf, seed_demo_data: bool) -> WorkerHandle {
    let (cmd_tx, cmd_rx) = mpsc::channel::<DbCommand>();
    let (ev_tx, ev_rx) = mpsc::channel::<DbEvent>();

    thread::Builder::new()
        .name("supra-db-worker".into())
        .spawn(move || {
            let db = match Database::open(&db_path) {
                Ok(d) => d,
                Err(e) => {
                    let _ = ev_tx.send(DbEvent::Error {
                        message: format!("Failed to open SQLite DB: {e}"),
                    });
                    return;
                }
            };

            if seed_demo_data {
                if let Err(e) = seed_demo(&db) {
                    let _ = ev_tx.send(DbEvent::Error {
                        message: format!("Demo seed error: {e}"),
                    });
                }
            }

            // Push initial snapshot right away
            if let Ok(snap) = repo::load_snapshot(&db) {
                let _ = ev_tx.send(DbEvent::SnapshotLoaded(Box::new(snap)));
            }

            while let Ok(cmd) = cmd_rx.recv() {
                let event = handle_command(&db, cmd);
                if ev_tx.send(event).is_err() {
                    break;
                }
            }
        })
        .expect("failed to spawn supra-db-worker thread");

    WorkerHandle {
        tx: cmd_tx,
        rx: ev_rx,
    }
}

fn handle_command(db: &Database, cmd: DbCommand) -> DbEvent {
    let result: Result<String> = match cmd {
        DbCommand::LoadSnapshot => return match repo::load_snapshot(db) {
            Ok(snap) => DbEvent::SnapshotLoaded(Box::new(snap)),
            Err(e) => DbEvent::Error { message: e.to_string() },
        },
        DbCommand::CreateEmployee { actor_role, input } => {
            repo::create_employee(db, actor_role, &input).map(|id| format!("Created employee {id}"))
        }
        DbCommand::ArchiveEmployee {
            actor_role,
            employee_id,
        } => repo::archive_employee(db, actor_role, &employee_id)
            .map(|_| "Employee archived".to_string()),
        DbCommand::ToggleTask {
            actor_role,
            task_id,
            completed,
        } => repo::toggle_task(db, actor_role, &task_id, completed).map(|_| {
            if completed {
                "Task completed".to_string()
            } else {
                "Task reopened".to_string()
            }
        }),
        DbCommand::ClockIn {
            actor_role,
            employee_id,
            work_date,
            time_hhmm,
        } => repo::clock_in(db, actor_role, &employee_id, &work_date, &time_hhmm)
            .map(|_| format!("Clocked in at {time_hhmm}")),
        DbCommand::ClockOut {
            actor_role,
            employee_id,
            work_date,
            time_hhmm,
        } => repo::clock_out(db, actor_role, &employee_id, &work_date, &time_hhmm)
            .map(|_| format!("Clocked out at {time_hhmm}")),
        DbCommand::CreateLeaveRequest {
            actor_role,
            employee_id,
            leave_type_id,
            start_date,
            end_date,
            minutes,
            reason,
        } => repo::create_leave_request(
            db,
            actor_role,
            &employee_id,
            &leave_type_id,
            &start_date,
            &end_date,
            minutes,
            &reason,
        )
        .map(|_| "Leave request submitted".to_string()),
        DbCommand::DecideLeaveRequest {
            actor_role,
            request_id,
            decision,
        } => repo::decide_leave_request(db, actor_role, &request_id, decision)
            .map(|_| format!("Leave request marked {}", decision.label())),
        DbCommand::AdvancePayrollRun { actor_role, run_id } => {
            repo::advance_payroll_run(db, actor_role, &run_id)
                .map(|_| "Payroll run status advanced".to_string())
        }
        DbCommand::CreatePayrollRun {
            actor_role,
            period_label,
            period_start,
            period_end,
            pay_date,
            tax_rate_bps,
        } => repo::create_payroll_run(
            db,
            actor_role,
            &period_label,
            &period_start,
            &period_end,
            &pay_date,
            tax_rate_bps,
        )
        .map(|_| format!("Created payroll run: {period_label}")),
        DbCommand::MoveApplicationStage {
            actor_role,
            application_id,
            stage,
        } => repo::move_application_stage(db, actor_role, &application_id, stage)
            .map(|_| format!("Candidate moved to {}", stage.label())),
        DbCommand::ConvertCandidateToEmployee {
            actor_role,
            application_id,
        } => repo::convert_candidate_to_employee(db, actor_role, &application_id)
            .map(|id| format!("Candidate hired as employee {id}")),
        DbCommand::UpdateGoalProgress {
            actor_role,
            goal_id,
            progress_pct,
        } => repo::update_goal_progress(db, actor_role, &goal_id, progress_pct)
            .map(|_| format!("Goal updated to {progress_pct}%")),
        DbCommand::AcknowledgePolicy {
            actor_role,
            document_id,
            employee_id,
        } => repo::acknowledge_policy(db, actor_role, &document_id, &employee_id)
            .map(|_| "Policy acknowledgment recorded".to_string()),
        DbCommand::ReturnAsset {
            actor_role,
            asset_id,
            condition_in,
        } => repo::return_asset(db, actor_role, &asset_id, &condition_in)
            .map(|_| "Asset marked returned".to_string()),
        DbCommand::CreateAnnouncement {
            actor_role,
            title,
            body,
            author,
        } => repo::create_announcement(db, actor_role, &title, &body, &author)
            .map(|_| "Announcement published".to_string()),
        DbCommand::RunBackup {
            actor_role,
            destination_path,
        } => {
            if let Err(e) = require(actor_role, Action::BackupRestore) {
                return DbEvent::Error {
                    message: e.to_string(),
                };
            }
            return match atomic_backup(db, &destination_path) {
                Ok(ok) => {
                    let _ = repo::append_audit(
                        db,
                        &NewAuditEntry::new(
                            "local-user",
                            actor_role,
                            "BACKUP_DB",
                            "database",
                            &destination_path,
                            format!("Atomic SQLite backup completed (integrity_ok={ok})"),
                        ),
                    );
                    DbEvent::BackupCompleted {
                        path: destination_path,
                        integrity_ok: ok,
                    }
                }
                Err(e) => DbEvent::Error {
                    message: format!("Backup failed: {e}"),
                },
            };
        }
        DbCommand::RecordAuditExport {
            actor_role,
            export_kind,
            redacted,
        } => {
            if !redacted {
                if let Err(e) = require(actor_role, Action::ExportUnredacted) {
                    return DbEvent::Error {
                        message: e.to_string(),
                    };
                }
            }
            repo::append_audit(
                db,
                &NewAuditEntry::new(
                    "local-user",
                    actor_role,
                    "EXPORT",
                    "export",
                    &export_kind,
                    format!("Exported {export_kind} (redacted={redacted})"),
                ),
            )
            .map(|_| format!("Exported {export_kind}"))
        }
    };

    match result {
        Ok(message) => match repo::load_snapshot(db) {
            Ok(snapshot) => DbEvent::MutationOk {
                message,
                snapshot: Box::new(snapshot),
            },
            Err(e) => DbEvent::Error {
                message: e.to_string(),
            },
        },
        Err(e) => DbEvent::Error {
            message: e.to_string(),
        },
    }
}

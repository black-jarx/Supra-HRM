use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use gpui::{AsyncApp, Context, WeakEntity};
use supra_core::commands::{DbCommand, DbEvent};
use supra_core::models::{AppSnapshot, ApplicationStage, LeaveStatus};
use supra_core::Role;
use supra_db::{spawn_worker, WorkerHandle};
use supra_io::{
    export_employees_csv, export_employees_xlsx, export_payroll_bank_csv, export_timesheets_csv,
    generate_payslip_pdf,
};

use crate::theme::{Density, ThemeMode, ThemeTokens};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavSection {
    #[default]
    Dashboard,
    Directory,
    OrgChart,
    Lifecycle,
    Attendance,
    Leave,
    Payroll,
    Recruiting,
    Performance,
    Docs,
    Assets,
    Settings,
}

impl NavSection {
    pub const ALL: [NavSection; 12] = [
        NavSection::Dashboard,
        NavSection::Directory,
        NavSection::OrgChart,
        NavSection::Lifecycle,
        NavSection::Attendance,
        NavSection::Leave,
        NavSection::Payroll,
        NavSection::Recruiting,
        NavSection::Performance,
        NavSection::Docs,
        NavSection::Assets,
        NavSection::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            NavSection::Dashboard => "Dashboard",
            NavSection::Directory => "Directory",
            NavSection::OrgChart => "Org Chart",
            NavSection::Lifecycle => "Onboarding",
            NavSection::Attendance => "Attendance",
            NavSection::Leave => "Leave",
            NavSection::Payroll => "Payroll",
            NavSection::Recruiting => "Recruiting",
            NavSection::Performance => "Performance",
            NavSection::Docs => "Docs & Policies",
            NavSection::Assets => "Assets",
            NavSection::Settings => "Settings & Audit",
        }
    }

    pub fn short_icon(self) -> &'static str {
        match self {
            NavSection::Dashboard => "◈",
            NavSection::Directory => "◎",
            NavSection::OrgChart => "⌘",
            NavSection::Lifecycle => "☑",
            NavSection::Attendance => "◷",
            NavSection::Leave => "◫",
            NavSection::Payroll => "$",
            NavSection::Recruiting => "⊕",
            NavSection::Performance => "★",
            NavSection::Docs => "▤",
            NavSection::Assets => "⬡",
            NavSection::Settings => "⚙",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InspectorTab {
    #[default]
    Overview,
    CompHistory,
    Reporting,
    Docs,
    Assets,
    Leave,
    Attendance,
    Reviews,
    Audit,
}

impl InspectorTab {
    pub const ALL: [InspectorTab; 9] = [
        InspectorTab::Overview,
        InspectorTab::CompHistory,
        InspectorTab::Reporting,
        InspectorTab::Docs,
        InspectorTab::Assets,
        InspectorTab::Leave,
        InspectorTab::Attendance,
        InspectorTab::Reviews,
        InspectorTab::Audit,
    ];

    pub fn label(self) -> &'static str {
        match self {
            InspectorTab::Overview => "Overview",
            InspectorTab::CompHistory => "Comp",
            InspectorTab::Reporting => "Line",
            InspectorTab::Docs => "Docs",
            InspectorTab::Assets => "Assets",
            InspectorTab::Leave => "PTO",
            InspectorTab::Attendance => "Time",
            InspectorTab::Reviews => "Reviews",
            InspectorTab::Audit => "Audit",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub is_error: bool,
}

pub struct SupraApp {
    pub worker: WorkerHandle,
    pub snapshot: AppSnapshot,
    pub active_section: NavSection,
    pub active_role: Role,
    pub theme_mode: ThemeMode,
    pub density: Density,
    pub sidebar_collapsed: bool,
    pub redact_compensation: bool,
    pub command_palette_open: bool,
    pub shortcuts_modal_open: bool,
    pub directory_card_view: bool,
    pub selected_employee_id: Option<String>,
    pub inspector_tab: InspectorTab,
    pub dept_filter: Option<String>,
    pub collapsed_org_nodes: HashSet<String>,
    pub toast: Option<Toast>,
    pub loading: bool,
    pub export_dir: PathBuf,
}

impl SupraApp {
    pub fn new(db_path: PathBuf, seed_demo: bool, cx: &mut Context<Self>) -> Self {
        let export_dir = db_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| p.join("exports"))
            .unwrap_or_else(|| PathBuf::from("exports"));
        let _ = std::fs::create_dir_all(&export_dir);

        let worker = spawn_worker(db_path, seed_demo);

        // Background poller delivers SQLite worker results without blocking GPUI render
        cx.spawn(async move |this: WeakEntity<SupraApp>, cx: &mut AsyncApp| loop {
            cx.background_executor()
                .timer(Duration::from_millis(90))
                .await;
            let res = this.update(cx, |app, cx| {
                if app.poll_worker() {
                    cx.notify();
                }
            });
            if res.is_err() {
                break;
            }
        })
        .detach();

        Self {
            worker,
            snapshot: AppSnapshot::default(),
            active_section: NavSection::Dashboard,
            active_role: Role::Admin,
            theme_mode: ThemeMode::Dark,
            density: Density::Comfortable,
            sidebar_collapsed: false,
            redact_compensation: false,
            command_palette_open: false,
            shortcuts_modal_open: false,
            directory_card_view: false,
            selected_employee_id: None,
            inspector_tab: InspectorTab::Overview,
            dept_filter: None,
            collapsed_org_nodes: HashSet::new(),
            toast: None,
            loading: true,
            export_dir,
        }
    }

    pub fn tokens(&self) -> ThemeTokens {
        ThemeTokens::from_mode(self.theme_mode, self.density)
    }

    pub fn send(&mut self, cmd: DbCommand) {
        self.loading = true;
        self.worker.send(cmd);
    }

    pub fn poll_worker(&mut self) -> bool {
        let events = self.worker.drain_events();
        if events.is_empty() {
            return false;
        }
        for ev in events {
            self.loading = false;
            match ev {
                DbEvent::SnapshotLoaded(snap) => {
                    self.snapshot = *snap;
                }
                DbEvent::MutationOk { message, snapshot } => {
                    self.snapshot = *snapshot;
                    self.toast = Some(Toast {
                        message,
                        is_error: false,
                    });
                }
                DbEvent::BackupCompleted { path, integrity_ok } => {
                    self.toast = Some(Toast {
                        message: format!("Backup saved to {path} (integrity_ok={integrity_ok})"),
                        is_error: !integrity_ok,
                    });
                }
                DbEvent::Error { message } => {
                    self.toast = Some(Toast {
                        message,
                        is_error: true,
                    });
                }
            }
        }
        true
    }

    pub fn decide_leave(&mut self, request_id: String, decision: LeaveStatus) {
        self.send(DbCommand::DecideLeaveRequest {
            actor_role: self.active_role,
            request_id,
            decision,
        });
    }

    pub fn move_application(&mut self, application_id: String, stage: ApplicationStage) {
        self.send(DbCommand::MoveApplicationStage {
            actor_role: self.active_role,
            application_id,
            stage,
        });
    }

    pub fn hire_candidate(&mut self, application_id: String) {
        self.send(DbCommand::ConvertCandidateToEmployee {
            actor_role: self.active_role,
            application_id,
        });
    }

    pub fn trigger_backup(&mut self) {
        let stamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let dest = self
            .export_dir
            .parent()
            .unwrap_or(&self.export_dir)
            .join("backups")
            .join(format!("supra_backup_{stamp}.db"));
        self.send(DbCommand::RunBackup {
            actor_role: self.active_role,
            destination_path: dest.display().to_string(),
        });
    }

    pub fn export_employees_csv_now(&mut self) {
        let dest = self.export_dir.join("employees.csv");
        match export_employees_csv(&self.snapshot.employees, &dest, self.redact_compensation) {
            Ok(_) => {
                self.send(DbCommand::RecordAuditExport {
                    actor_role: self.active_role,
                    export_kind: "employees.csv".into(),
                    redacted: self.redact_compensation,
                });
            }
            Err(e) => {
                self.toast = Some(Toast {
                    message: e.to_string(),
                    is_error: true,
                });
            }
        }
    }

    pub fn export_employees_xlsx_now(&mut self) {
        let dest = self.export_dir.join("employees.xlsx");
        match export_employees_xlsx(&self.snapshot.employees, &dest, self.redact_compensation) {
            Ok(_) => {
                self.send(DbCommand::RecordAuditExport {
                    actor_role: self.active_role,
                    export_kind: "employees.xlsx".into(),
                    redacted: self.redact_compensation,
                });
            }
            Err(e) => {
                self.toast = Some(Toast {
                    message: e.to_string(),
                    is_error: true,
                });
            }
        }
    }

    pub fn export_bank_csv_now(&mut self) {
        let dest = self.export_dir.join("payroll_bank.csv");
        match export_payroll_bank_csv(
            &self.snapshot.payroll_items,
            &dest,
            self.redact_compensation,
        ) {
            Ok(_) => {
                self.send(DbCommand::RecordAuditExport {
                    actor_role: self.active_role,
                    export_kind: "payroll_bank.csv".into(),
                    redacted: self.redact_compensation,
                });
            }
            Err(e) => {
                self.toast = Some(Toast {
                    message: e.to_string(),
                    is_error: true,
                });
            }
        }
    }

    pub fn export_timesheets_csv_now(&mut self) {
        let dest = self.export_dir.join("timesheets.csv");
        match export_timesheets_csv(&self.snapshot.attendance, &dest) {
            Ok(_) => {
                self.send(DbCommand::RecordAuditExport {
                    actor_role: self.active_role,
                    export_kind: "timesheets.csv".into(),
                    redacted: false,
                });
            }
            Err(e) => {
                self.toast = Some(Toast {
                    message: e.to_string(),
                    is_error: true,
                });
            }
        }
    }

    pub fn export_sample_payslip_pdf(&mut self) {
        if let (Some(run), Some(item)) = (
            self.snapshot.payroll_runs.first(),
            self.snapshot.payroll_items.first(),
        ) {
            let dest = self
                .export_dir
                .join(format!("payslip_{}.pdf", item.employee_number));
            match generate_payslip_pdf(&self.snapshot.org_name, run, item, &dest) {
                Ok(_) => {
                    self.send(DbCommand::RecordAuditExport {
                        actor_role: self.active_role,
                        export_kind: format!("payslip_{}.pdf", item.employee_number),
                        redacted: false,
                    });
                }
                Err(e) => {
                    self.toast = Some(Toast {
                        message: e.to_string(),
                        is_error: true,
                    });
                }
            }
        }
    }
}

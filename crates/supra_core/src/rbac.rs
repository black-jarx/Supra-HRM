use serde::{Deserialize, Serialize};
use std::fmt;

use crate::error::{Result, SupraError};

/// Built-in RBAC roles matching the Supra HRM specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Role {
    #[default]
    Admin,
    HrManager,
    PayrollLead,
    Manager,
    ReadOnly,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Admin,
        Role::HrManager,
        Role::PayrollLead,
        Role::Manager,
        Role::ReadOnly,
    ];

    pub fn as_id(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::HrManager => "hr_manager",
            Role::PayrollLead => "payroll_lead",
            Role::Manager => "manager",
            Role::ReadOnly => "read_only",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Role::Admin => "Admin",
            Role::HrManager => "HR Manager",
            Role::PayrollLead => "Payroll Lead",
            Role::Manager => "Manager",
            Role::ReadOnly => "Read-Only",
        }
    }

    pub fn from_id(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "admin" => Role::Admin,
            "hr_manager" | "hr manager" => Role::HrManager,
            "payroll_lead" | "payroll lead" => Role::PayrollLead,
            "manager" => Role::Manager,
            _ => Role::ReadOnly,
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Sensitive actions guarded by RBAC checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    ViewDirectory,
    EditEmployee,
    ArchiveEmployee,
    ViewCompensation,
    EditCompensation,
    RunPayroll,
    LockPayroll,
    ApproveLeave,
    EditAttendance,
    ManageRecruiting,
    ManagePerformance,
    ManageDocs,
    ManageAssets,
    ManageAnnouncements,
    ManageSettings,
    BackupRestore,
    ExportUnredacted,
    ViewAuditLog,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

/// Pure permission matrix check.
pub fn can(role: Role, action: Action) -> bool {
    match role {
        Role::Admin => true,
        Role::HrManager => !matches!(
            action,
            Action::LockPayroll | Action::ManageSettings | Action::BackupRestore
        ),
        Role::PayrollLead => matches!(
            action,
            Action::ViewDirectory
                | Action::ViewCompensation
                | Action::EditCompensation
                | Action::RunPayroll
                | Action::LockPayroll
                | Action::ExportUnredacted
                | Action::ViewAuditLog
        ),
        Role::Manager => matches!(
            action,
            Action::ViewDirectory
                | Action::ApproveLeave
                | Action::EditAttendance
                | Action::ManageRecruiting
                | Action::ManagePerformance
        ),
        Role::ReadOnly => matches!(action, Action::ViewDirectory),
    }
}

/// Returns `Err(SupraError::PermissionDenied)` if `role` cannot perform `action`.
pub fn require(role: Role, action: Action) -> Result<()> {
    if can(role, action) {
        Ok(())
    } else {
        Err(SupraError::PermissionDenied {
            role: role.label().to_string(),
            action: action.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rbac_matrix_enforces_least_privilege() {
        assert!(can(Role::Admin, Action::BackupRestore));
        assert!(can(Role::PayrollLead, Action::LockPayroll));
        assert!(!can(Role::HrManager, Action::LockPayroll));
        assert!(!can(Role::Manager, Action::ViewCompensation));
        assert!(!can(Role::ReadOnly, Action::EditEmployee));
        assert!(can(Role::ReadOnly, Action::ViewDirectory));
        assert!(require(Role::ReadOnly, Action::RunPayroll).is_err());
    }
}

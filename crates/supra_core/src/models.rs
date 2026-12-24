use serde::{Deserialize, Serialize};

use crate::money::Currency;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Department {
    pub id: String,
    pub name: String,
    pub code: String,
    pub color_hex: String,
    pub head_id: Option<String>,
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub id: String,
    pub name: String,
    pub country: String,
    pub timezone: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EmploymentType {
    #[default]
    FullTime,
    PartTime,
    Contractor,
    Intern,
}

impl EmploymentType {
    pub fn as_db(self) -> &'static str {
        match self {
            EmploymentType::FullTime => "full_time",
            EmploymentType::PartTime => "part_time",
            EmploymentType::Contractor => "contractor",
            EmploymentType::Intern => "intern",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            EmploymentType::FullTime => "Full-Time",
            EmploymentType::PartTime => "Part-Time",
            EmploymentType::Contractor => "Contractor",
            EmploymentType::Intern => "Intern",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "part_time" => EmploymentType::PartTime,
            "contractor" => EmploymentType::Contractor,
            "intern" => EmploymentType::Intern,
            _ => EmploymentType::FullTime,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum EmployeeStatus {
    #[default]
    Active,
    Onboarding,
    OnLeave,
    Offboarding,
    Terminated,
}

impl EmployeeStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            EmployeeStatus::Active => "active",
            EmployeeStatus::Onboarding => "onboarding",
            EmployeeStatus::OnLeave => "on_leave",
            EmployeeStatus::Offboarding => "offboarding",
            EmployeeStatus::Terminated => "terminated",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            EmployeeStatus::Active => "Active",
            EmployeeStatus::Onboarding => "Onboarding",
            EmployeeStatus::OnLeave => "On Leave",
            EmployeeStatus::Offboarding => "Offboarding",
            EmployeeStatus::Terminated => "Terminated",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "onboarding" => EmployeeStatus::Onboarding,
            "on_leave" => EmployeeStatus::OnLeave,
            "offboarding" => EmployeeStatus::Offboarding,
            "terminated" => EmployeeStatus::Terminated,
            _ => EmployeeStatus::Active,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Employee {
    pub id: String,
    pub employee_number: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub department_id: String,
    pub department_name: String,
    pub location_id: String,
    pub location_name: String,
    pub job_title: String,
    pub manager_id: Option<String>,
    pub manager_name: Option<String>,
    pub employment_type: EmploymentType,
    pub status: EmployeeStatus,
    pub hire_date: String,
    pub probation_end: Option<String>,
    pub salary_minor: i64,
    pub currency: Currency,
    pub pay_frequency: String,
    pub tax_code: String,
}

impl Employee {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn initials(&self) -> String {
        let f = self.first_name.chars().next().unwrap_or('?');
        let l = self.last_name.chars().next().unwrap_or('?');
        format!("{}{}", f.to_ascii_uppercase(), l.to_ascii_uppercase())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewEmployeeInput {
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub phone: String,
    pub department_id: String,
    pub location_id: String,
    pub job_title: String,
    pub manager_id: Option<String>,
    pub employment_type: EmploymentType,
    pub hire_date: String,
    pub salary_minor: i64,
    pub currency: Currency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompensationRecord {
    pub id: String,
    pub employee_id: String,
    pub effective_date: String,
    pub salary_minor: i64,
    pub currency: Currency,
    pub reason: String,
    pub created_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmployeeTask {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub title: String,
    pub kind: String,
    pub owner_role: String,
    pub due_date: String,
    pub completed: bool,
    pub final_pay_ready: bool,
    pub asset_returned: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShiftTemplate {
    pub id: String,
    pub name: String,
    pub start_hhmm: String,
    pub end_hhmm: String,
    pub break_minutes: i64,
    pub grace_minutes: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendanceLog {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub work_date: String,
    pub clock_in: Option<String>,
    pub clock_out: Option<String>,
    pub worked_minutes: i64,
    pub overtime_minutes: i64,
    pub late_flag: bool,
    pub reason_code: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveType {
    pub id: String,
    pub code: String,
    pub name: String,
    pub paid: bool,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeavePolicy {
    pub id: String,
    pub leave_type_id: String,
    pub leave_type_name: String,
    pub name: String,
    pub accrual_minutes_monthly: i64,
    pub carryover_cap_minutes: i64,
    pub max_balance_minutes: i64,
    pub requires_approval: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveBalance {
    pub employee_id: String,
    pub employee_name: String,
    pub leave_type_id: String,
    pub leave_type_name: String,
    pub year: i32,
    pub accrued_minutes: i64,
    pub used_minutes: i64,
    pub carryover_minutes: i64,
}

impl LeaveBalance {
    pub fn remaining_minutes(&self) -> i64 {
        self.carryover_minutes + self.accrued_minutes - self.used_minutes
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum LeaveStatus {
    #[default]
    Pending,
    Approved,
    Rejected,
    Cancelled,
}

impl LeaveStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            LeaveStatus::Pending => "pending",
            LeaveStatus::Approved => "approved",
            LeaveStatus::Rejected => "rejected",
            LeaveStatus::Cancelled => "cancelled",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            LeaveStatus::Pending => "Pending",
            LeaveStatus::Approved => "Approved",
            LeaveStatus::Rejected => "Rejected",
            LeaveStatus::Cancelled => "Cancelled",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "approved" => LeaveStatus::Approved,
            "rejected" => LeaveStatus::Rejected,
            "cancelled" => LeaveStatus::Cancelled,
            _ => LeaveStatus::Pending,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRequest {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub leave_type_id: String,
    pub leave_type_name: String,
    pub start_date: String,
    pub end_date: String,
    pub minutes: i64,
    pub status: LeaveStatus,
    pub reason: String,
    pub overlap_warning: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PayrollStatus {
    #[default]
    Draft,
    Review,
    Locked,
    Paid,
}

impl PayrollStatus {
    pub fn as_db(self) -> &'static str {
        match self {
            PayrollStatus::Draft => "draft",
            PayrollStatus::Review => "review",
            PayrollStatus::Locked => "locked",
            PayrollStatus::Paid => "paid",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PayrollStatus::Draft => "Draft",
            PayrollStatus::Review => "In Review",
            PayrollStatus::Locked => "Locked",
            PayrollStatus::Paid => "Paid",
        }
    }

    pub fn next(self) -> Option<PayrollStatus> {
        match self {
            PayrollStatus::Draft => Some(PayrollStatus::Review),
            PayrollStatus::Review => Some(PayrollStatus::Locked),
            PayrollStatus::Locked => Some(PayrollStatus::Paid),
            PayrollStatus::Paid => None,
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "review" => PayrollStatus::Review,
            "locked" => PayrollStatus::Locked,
            "paid" => PayrollStatus::Paid,
            _ => PayrollStatus::Draft,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayrollRun {
    pub id: String,
    pub period_label: String,
    pub period_start: String,
    pub period_end: String,
    pub pay_date: String,
    pub status: PayrollStatus,
    pub currency: Currency,
    pub gross_minor: i64,
    pub tax_minor: i64,
    pub deduction_minor: i64,
    pub net_minor: i64,
    pub template_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayrollItem {
    pub id: String,
    pub run_id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub employee_number: String,
    pub base_minor: i64,
    pub overtime_minor: i64,
    pub bonus_minor: i64,
    pub gross_minor: i64,
    pub tax_minor: i64,
    pub deduction_minor: i64,
    pub net_minor: i64,
    pub currency: Currency,
    pub tax_rate_bps: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobPosting {
    pub id: String,
    pub title: String,
    pub department_name: String,
    pub location_name: String,
    pub status: String,
    pub headcount: i64,
    pub band_min_minor: i64,
    pub band_max_minor: i64,
    pub currency: Currency,
    pub applicant_count: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ApplicationStage {
    #[default]
    Applied,
    Screening,
    Interview,
    Offer,
    Hired,
    Rejected,
}

impl ApplicationStage {
    pub const KANBAN: [ApplicationStage; 5] = [
        ApplicationStage::Applied,
        ApplicationStage::Screening,
        ApplicationStage::Interview,
        ApplicationStage::Offer,
        ApplicationStage::Hired,
    ];

    pub fn as_db(self) -> &'static str {
        match self {
            ApplicationStage::Applied => "applied",
            ApplicationStage::Screening => "screening",
            ApplicationStage::Interview => "interview",
            ApplicationStage::Offer => "offer",
            ApplicationStage::Hired => "hired",
            ApplicationStage::Rejected => "rejected",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ApplicationStage::Applied => "Applied",
            ApplicationStage::Screening => "Screening",
            ApplicationStage::Interview => "Interview",
            ApplicationStage::Offer => "Offer",
            ApplicationStage::Hired => "Hired",
            ApplicationStage::Rejected => "Rejected",
        }
    }

    pub fn next(self) -> Option<ApplicationStage> {
        match self {
            ApplicationStage::Applied => Some(ApplicationStage::Screening),
            ApplicationStage::Screening => Some(ApplicationStage::Interview),
            ApplicationStage::Interview => Some(ApplicationStage::Offer),
            ApplicationStage::Offer => Some(ApplicationStage::Hired),
            ApplicationStage::Hired | ApplicationStage::Rejected => None,
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "screening" => ApplicationStage::Screening,
            "interview" => ApplicationStage::Interview,
            "offer" => ApplicationStage::Offer,
            "hired" => ApplicationStage::Hired,
            "rejected" => ApplicationStage::Rejected,
            _ => ApplicationStage::Applied,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationCard {
    pub id: String,
    pub job_id: String,
    pub job_title: String,
    pub candidate_id: String,
    pub candidate_name: String,
    pub candidate_email: String,
    pub source: String,
    pub stage: ApplicationStage,
    pub rating: Option<i64>,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewCycle {
    pub id: String,
    pub name: String,
    pub start_date: String,
    pub end_date: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceReview {
    pub id: String,
    pub cycle_name: String,
    pub employee_id: String,
    pub employee_name: String,
    pub reviewer_name: Option<String>,
    pub self_rating: Option<i64>,
    pub manager_rating: Option<i64>,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Goal {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub title: String,
    pub description: String,
    pub progress_pct: i64,
    pub due_date: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OneOnOne {
    pub id: String,
    pub employee_name: String,
    pub manager_name: Option<String>,
    pub meeting_date: String,
    pub notes: String,
    pub action_items: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentRecord {
    pub id: String,
    pub title: String,
    pub category: String,
    pub employee_name: Option<String>,
    pub file_name: Option<String>,
    pub expires_on: Option<String>,
    pub requires_ack: bool,
    pub ack_count: i64,
    pub version_tag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetRecord {
    pub id: String,
    pub asset_tag: String,
    pub name: String,
    pub category: String,
    pub serial_number: String,
    pub warranty_end: Option<String>,
    pub value_minor: i64,
    pub currency: Currency,
    pub status: String,
    pub condition_note: String,
    pub assigned_to_id: Option<String>,
    pub assigned_to_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Announcement {
    pub id: String,
    pub title: String,
    pub body: String,
    pub author: String,
    pub pinned: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    pub id: i64,
    pub actor_id: String,
    pub actor_role: String,
    pub action: String,
    pub entity_type: String,
    pub entity_id: String,
    pub summary: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeptHeadcount {
    pub department: String,
    pub color_hex: String,
    pub count: i64,
    pub budget_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardSnapshot {
    pub total_headcount: i64,
    pub active_count: i64,
    pub onboarding_count: i64,
    pub open_roles: i64,
    pub pending_leave_approvals: i64,
    pub on_leave_today: i64,
    pub expiring_docs: i64,
    pub probation_endings: i64,
    pub attendance_rate_pct: i64,
    pub dept_breakdown: Vec<DeptHeadcount>,
}

/// Complete read snapshot pushed from the SQLite worker thread to the GPUI view layer.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppSnapshot {
    pub org_name: String,
    pub db_path: String,
    pub db_healthy: bool,
    pub dashboard: DashboardSnapshot,
    pub departments: Vec<Department>,
    pub locations: Vec<Location>,
    pub employees: Vec<Employee>,
    pub compensation_history: Vec<CompensationRecord>,
    pub tasks: Vec<EmployeeTask>,
    pub shifts: Vec<ShiftTemplate>,
    pub attendance: Vec<AttendanceLog>,
    pub leave_types: Vec<LeaveType>,
    pub leave_policies: Vec<LeavePolicy>,
    pub leave_balances: Vec<LeaveBalance>,
    pub leave_requests: Vec<LeaveRequest>,
    pub payroll_runs: Vec<PayrollRun>,
    pub payroll_items: Vec<PayrollItem>,
    pub jobs: Vec<JobPosting>,
    pub applications: Vec<ApplicationCard>,
    pub review_cycles: Vec<ReviewCycle>,
    pub reviews: Vec<PerformanceReview>,
    pub goals: Vec<Goal>,
    pub one_on_ones: Vec<OneOnOne>,
    pub documents: Vec<DocumentRecord>,
    pub assets: Vec<AssetRecord>,
    pub announcements: Vec<Announcement>,
    pub audit_logs: Vec<AuditLogEntry>,
}

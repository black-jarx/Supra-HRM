use rust_xlsxwriter::{Format, Workbook};
use std::path::Path;

use supra_core::models::Employee;
use supra_core::money::Money;
use supra_core::{Result, SupraError};

/// Export the employee directory to an Excel `.xlsx` workbook.
pub fn export_employees_xlsx(
    employees: &[Employee],
    dest: impl AsRef<Path>,
    redacted: bool,
) -> Result<()> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Employees")
        .map_err(|e| SupraError::Io(e.to_string()))?;

    let header_fmt = Format::new().set_bold();
    let headers = [
        "Emp #",
        "First Name",
        "Last Name",
        "Email",
        "Department",
        "Location",
        "Job Title",
        "Status",
        "Hire Date",
        "Salary",
        "Currency",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet
            .write_string_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| SupraError::Io(e.to_string()))?;
    }

    for (idx, e) in employees.iter().enumerate() {
        let row = (idx + 1) as u32;
        let salary = if redacted {
            "REDACTED".to_string()
        } else {
            Money::new(e.salary_minor, e.currency).format_display(false)
        };
        let vals = [
            e.employee_number.as_str(),
            e.first_name.as_str(),
            e.last_name.as_str(),
            e.email.as_str(),
            e.department_name.as_str(),
            e.location_name.as_str(),
            e.job_title.as_str(),
            e.status.label(),
            e.hire_date.as_str(),
            salary.as_str(),
            e.currency.as_code(),
        ];
        for (col, v) in vals.iter().enumerate() {
            sheet
                .write_string(row, col as u16, *v)
                .map_err(|err| SupraError::Io(err.to_string()))?;
        }
    }

    workbook
        .save(dest)
        .map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(())
}

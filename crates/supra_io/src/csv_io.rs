use std::fs::File;
use std::path::Path;

use supra_core::csv_validation::{
    validate_employee_headers, validate_employee_row, CsvDryRunReport, CsvRowError,
};
use supra_core::models::{AttendanceLog, Employee, PayrollItem};
use supra_core::money::Money;
use supra_core::{Result, SupraError};

/// Stream-parse an employee CSV file and return a dry-run validation report without modifying SQLite.
pub fn preview_employee_csv(path: impl AsRef<Path>) -> Result<CsvDryRunReport> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(true)
        .flexible(true)
        .from_path(path)
        .map_err(|e| SupraError::Io(e.to_string()))?;

    let headers: Vec<String> = reader
        .headers()
        .map_err(|e| SupraError::Io(e.to_string()))?
        .iter()
        .map(|s| s.to_string())
        .collect();

    let missing = validate_employee_headers(&headers);
    if !missing.is_empty() {
        return Err(SupraError::Validation {
            field: "csv_headers".into(),
            message: format!("missing required headers: {}", missing.join(", ")),
        });
    }

    let col_idx = |name: &str| -> usize {
        headers
            .iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
            .unwrap_or(usize::MAX)
    };
    let get = |rec: &csv::StringRecord, name: &str| -> String {
        let i = col_idx(name);
        if i == usize::MAX {
            String::new()
        } else {
            rec.get(i).unwrap_or("").to_string()
        }
    };

    let mut parsed_rows = Vec::new();
    let mut errors = Vec::new();

    for (idx, rec_res) in reader.records().enumerate() {
        let row_num = idx + 2;
        match rec_res {
            Ok(rec) => match validate_employee_row(
                row_num,
                &get(&rec, "first_name"),
                &get(&rec, "last_name"),
                &get(&rec, "email"),
                &get(&rec, "department"),
                &get(&rec, "job_title"),
                &get(&rec, "hire_date"),
                &get(&rec, "salary"),
                &get(&rec, "currency"),
            ) {
                Ok(emp) => parsed_rows.push(emp),
                Err(e) => errors.push(e),
            },
            Err(e) => errors.push(CsvRowError {
                row_number: row_num,
                field: "row".into(),
                message: e.to_string(),
            }),
        }
    }

    Ok(CsvDryRunReport {
        valid_count: parsed_rows.len(),
        errors,
        parsed_rows,
    })
}

/// Export employees to CSV, honoring the privacy `redacted` flag.
pub fn export_employees_csv(
    employees: &[Employee],
    dest: impl AsRef<Path>,
    redacted: bool,
) -> Result<()> {
    let file = File::create(dest).map_err(|e| SupraError::Io(e.to_string()))?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record([
        "employee_number",
        "first_name",
        "last_name",
        "email",
        "department",
        "location",
        "job_title",
        "status",
        "hire_date",
        "salary",
        "currency",
    ])
    .map_err(|e| SupraError::Io(e.to_string()))?;

    for e in employees {
        let salary = if redacted {
            "REDACTED".to_string()
        } else {
            Money::new(e.salary_minor, e.currency).format_plain()
        };
        wtr.write_record([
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
        ])
        .map_err(|err| SupraError::Io(err.to_string()))?;
    }
    wtr.flush().map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(())
}

/// Export a bank-ready payroll disbursement CSV for a pay run.
pub fn export_payroll_bank_csv(
    items: &[PayrollItem],
    dest: impl AsRef<Path>,
    redacted: bool,
) -> Result<()> {
    let file = File::create(dest).map_err(|e| SupraError::Io(e.to_string()))?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record([
        "employee_number",
        "employee_name",
        "gross",
        "tax_template",
        "deductions",
        "net_pay",
        "currency",
    ])
    .map_err(|e| SupraError::Io(e.to_string()))?;

    for item in items {
        let fmt = |minor: i64| {
            if redacted {
                "REDACTED".to_string()
            } else {
                Money::new(minor, item.currency).format_plain()
            }
        };
        wtr.write_record([
            item.employee_number.as_str(),
            item.employee_name.as_str(),
            &fmt(item.gross_minor),
            &fmt(item.tax_minor),
            &fmt(item.deduction_minor),
            &fmt(item.net_minor),
            item.currency.as_code(),
        ])
        .map_err(|e| SupraError::Io(e.to_string()))?;
    }
    wtr.flush().map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(())
}

/// Export monthly attendance timesheets to CSV.
pub fn export_timesheets_csv(logs: &[AttendanceLog], dest: impl AsRef<Path>) -> Result<()> {
    let file = File::create(dest).map_err(|e| SupraError::Io(e.to_string()))?;
    let mut wtr = csv::Writer::from_writer(file);
    wtr.write_record([
        "work_date",
        "employee_name",
        "clock_in",
        "clock_out",
        "worked_minutes",
        "overtime_minutes",
        "late_flag",
        "reason_code",
    ])
    .map_err(|e| SupraError::Io(e.to_string()))?;

    for a in logs {
        wtr.write_record([
            a.work_date.as_str(),
            a.employee_name.as_str(),
            a.clock_in.as_deref().unwrap_or(""),
            a.clock_out.as_deref().unwrap_or(""),
            &a.worked_minutes.to_string(),
            &a.overtime_minutes.to_string(),
            if a.late_flag { "LATE" } else { "OK" },
            a.reason_code.as_str(),
        ])
        .map_err(|e| SupraError::Io(e.to_string()))?;
    }
    wtr.flush().map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(())
}

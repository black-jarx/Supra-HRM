use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::money::{parse_minor_units, Currency};
use crate::models::{EmploymentType, NewEmployeeInput};

/// Required canonical CSV headers for employee import.
pub const REQUIRED_EMPLOYEE_HEADERS: [&str; 6] = [
    "first_name",
    "last_name",
    "email",
    "department",
    "job_title",
    "salary",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvRowError {
    pub row_number: usize,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CsvDryRunReport {
    pub valid_count: usize,
    pub errors: Vec<CsvRowError>,
    pub parsed_rows: Vec<NewEmployeeInput>,
}

/// Validate that all required CSV headers are present (case-insensitive).
pub fn validate_employee_headers(headers: &[String]) -> Vec<String> {
    let present: HashSet<String> = headers
        .iter()
        .map(|h| h.trim().to_ascii_lowercase())
        .collect();
    REQUIRED_EMPLOYEE_HEADERS
        .iter()
        .filter(|req| !present.contains(**req))
        .map(|req| (*req).to_string())
        .collect()
}

/// Validate a single employee CSV row during dry-run import.
#[allow(clippy::too_many_arguments)]
pub fn validate_employee_row(
    row_number: usize,
    first_name: &str,
    last_name: &str,
    email: &str,
    department: &str,
    job_title: &str,
    hire_date: &str,
    salary_str: &str,
    currency_str: &str,
) -> std::result::Result<NewEmployeeInput, CsvRowError> {
    let fn_trim = first_name.trim();
    if fn_trim.is_empty() {
        return Err(CsvRowError {
            row_number,
            field: "first_name".into(),
            message: "first name is required".into(),
        });
    }
    let ln_trim = last_name.trim();
    if ln_trim.is_empty() {
        return Err(CsvRowError {
            row_number,
            field: "last_name".into(),
            message: "last name is required".into(),
        });
    }
    let email_trim = email.trim();
    if !email_trim.contains('@') || !email_trim.contains('.') {
        return Err(CsvRowError {
            row_number,
            field: "email".into(),
            message: format!("invalid email address: '{email_trim}'"),
        });
    }
    let salary_minor = parse_minor_units(salary_str).map_err(|e| CsvRowError {
        row_number,
        field: "salary".into(),
        message: e.to_string(),
    })?;
    if salary_minor < 0 {
        return Err(CsvRowError {
            row_number,
            field: "salary".into(),
            message: "salary cannot be negative".into(),
        });
    }
    let date_clean = if hire_date.trim().is_empty() {
        "2026-01-01"
    } else {
        hire_date.trim()
    };

    Ok(NewEmployeeInput {
        first_name: fn_trim.to_string(),
        last_name: ln_trim.to_string(),
        email: email_trim.to_string(),
        phone: String::new(),
        department_id: department.trim().to_string(),
        location_id: "loc-hq".to_string(),
        job_title: job_title.trim().to_string(),
        manager_id: None,
        employment_type: EmploymentType::FullTime,
        hire_date: date_clean.to_string(),
        salary_minor,
        currency: Currency::from_code(currency_str),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_and_row_validation() {
        let missing = validate_employee_headers(&[
            "first_name".into(),
            "last_name".into(),
            "email".into(),
        ]);
        assert_eq!(missing.len(), 3);

        let ok = validate_employee_row(
            2,
            "Ada",
            "Lovelace",
            "ada@acme.io",
            "Engineering",
            "Principal Engineer",
            "2026-02-01",
            "185000.00",
            "USD",
        );
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().salary_minor, 18_500_000);

        let bad = validate_employee_row(
            3,
            "Bob",
            "Smith",
            "not-an-email",
            "Sales",
            "AE",
            "2026-02-01",
            "90000",
            "USD",
        );
        assert!(bad.is_err());
    }
}

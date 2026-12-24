use std::fmt::Write as _;
use std::path::Path;

use supra_core::models::{PayrollItem, PayrollRun};
use supra_core::money::Money;
use supra_core::{Result, SupraError};

fn pdf_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)")
}

/// Generate a valid, self-contained PDF 1.4 payslip using pure Rust (zero native C dependencies).
pub fn generate_payslip_pdf(
    org_name: &str,
    run: &PayrollRun,
    item: &PayrollItem,
    dest: impl AsRef<Path>,
) -> Result<()> {
    let mut stream = String::new();
    let mut y = 760_i32;

    let mut add_line = |font: &str, size: i32, x: i32, y_pos: i32, text: &str| {
        let _ = writeln!(
            stream,
            "BT /{font} {size} Tf {x} {y_pos} Td ({}) Tj ET",
            pdf_escape(text)
        );
    };

    add_line("F2", 18, 56, y, &format!("{org_name} — Payslip"));
    y -= 22;
    add_line("F1", 10, 56, y, &format!("Period: {} ({} to {})  |  Pay Date: {}", run.period_label, run.period_start, run.period_end, run.pay_date));
    y -= 16;
    add_line("F1", 9, 56, y, &run.template_note);
    y -= 28;

    add_line("F2", 12, 56, y, &format!("Employee: {} ({})", item.employee_name, item.employee_number));
    y -= 26;

    let rows = [
        ("Base Pay", Money::new(item.base_minor, item.currency).format_display(false)),
        ("Overtime", Money::new(item.overtime_minor, item.currency).format_display(false)),
        ("Bonus", Money::new(item.bonus_minor, item.currency).format_display(false)),
        ("Gross Earnings", Money::new(item.gross_minor, item.currency).format_display(false)),
        (
            "Template Tax",
            format!("-{}", Money::new(item.tax_minor, item.currency).format_display(false)),
        ),
        (
            "Deductions",
            format!("-{}", Money::new(item.deduction_minor, item.currency).format_display(false)),
        ),
        ("Net Pay", Money::new(item.net_minor, item.currency).format_display(false)),
    ];

    for (i, (label, val)) in rows.iter().enumerate() {
        let is_total = i == 3 || i == 6;
        let font = if is_total { "F2" } else { "F1" };
        let sz = if i == 6 { 13 } else { 11 };
        add_line(font, sz, 64, y, label);
        add_line(font, sz, 360, y, val);
        y -= if is_total { 26 } else { 20 };
    }

    y -= 24;
    add_line("F1", 9, 56, y, "Generated locally by Supra HRM. Figures use exact integer minor-unit arithmetic.");

    let stream_bytes = stream.as_bytes();
    let mut pdf = Vec::with_capacity(2048);
    pdf.extend_from_slice(b"%PDF-1.4\n");

    let mut offsets = Vec::with_capacity(6);
    offsets.push(0_usize); // obj 0

    let push_obj = |buf: &mut Vec<u8>, offs: &mut Vec<usize>, id: usize, body: &[u8]| {
        offs.push(buf.len());
        let header = format!("{id} 0 obj\n");
        buf.extend_from_slice(header.as_bytes());
        buf.extend_from_slice(body);
        buf.extend_from_slice(b"\nendobj\n");
    };

    push_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");
    push_obj(&mut pdf, &mut offsets, 2, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>");
    push_obj(
        &mut pdf,
        &mut offsets,
        3,
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R /F2 5 0 R >> >> /Contents 6 0 R >>",
    );
    push_obj(&mut pdf, &mut offsets, 4, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>");
    push_obj(&mut pdf, &mut offsets, 5, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>");

    let mut obj6 = format!("<< /Length {} >>\nstream\n", stream_bytes.len()).into_bytes();
    obj6.extend_from_slice(stream_bytes);
    obj6.extend_from_slice(b"endstream");
    push_obj(&mut pdf, &mut offsets, 6, &obj6);

    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for off in &offsets[1..] {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );

    std::fs::write(dest, &pdf).map_err(|e| SupraError::Io(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use supra_core::models::PayrollStatus;
    use supra_core::Currency;

    #[test]
    fn generates_valid_pdf_header_and_trailer() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("payslip.pdf");
        let run = PayrollRun {
            id: "pr-1".into(),
            period_label: "December 2026".into(),
            period_start: "2026-12-01".into(),
            period_end: "2026-12-31".into(),
            pay_date: "2026-12-30".into(),
            status: PayrollStatus::Review,
            currency: Currency::USD,
            gross_minor: 900_000,
            tax_minor: 162_000,
            deduction_minor: 25_000,
            net_minor: 713_000,
            template_note: "Configurable tax template".into(),
        };
        let item = PayrollItem {
            id: "pi-1".into(),
            run_id: "pr-1".into(),
            employee_id: "emp-1".into(),
            employee_name: "Ada Lovelace".into(),
            employee_number: "SH-001".into(),
            base_minor: 850_000,
            overtime_minor: 50_000,
            bonus_minor: 0,
            gross_minor: 900_000,
            tax_minor: 162_000,
            deduction_minor: 25_000,
            net_minor: 713_000,
            currency: Currency::USD,
            tax_rate_bps: 1800,
        };
        generate_payslip_pdf("Supra Labs", &run, &item, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF-1.4\n"));
        assert!(bytes.ends_with(b"%%EOF\n"));
    }
}

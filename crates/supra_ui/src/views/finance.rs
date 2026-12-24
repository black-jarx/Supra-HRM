use gpui::{div, prelude::*, rgb, Context, Div};
use supra_core::commands::DbCommand;
use supra_core::models::PayrollStatus;
use supra_core::Money;

use crate::components::{card, section_title, status_pill};
use crate::state::SupraApp;
use crate::theme::ThemeTokens;

/// Module 7: Compensation & Payroll
pub fn render_payroll(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut runs = div().flex().flex_col().gap_2();
    for (idx, run) in app.snapshot.payroll_runs.iter().enumerate() {
        let rid = run.id.clone();
        let st_col = match run.status {
            PayrollStatus::Paid => t.success,
            PayrollStatus::Locked => t.accent,
            PayrollStatus::Review => t.warning,
            PayrollStatus::Draft => t.text_muted,
        };
        let gross = Money::new(run.gross_minor, run.currency).format_display(app.redact_compensation);
        let net = Money::new(run.net_minor, run.currency).format_display(app.redact_compensation);

        runs = runs.child(
            card(t).child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_base()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child(run.period_label.clone()),
                                    )
                                    .child(status_pill(run.status.label(), st_col)),
                            )
                            .child(div().text_xs().text_color(t.text_muted).child(format!(
                                "{} → {}  •  Pay Date: {}  •  Gross: {}  •  Net: {}",
                                run.period_start, run.period_end, run.pay_date, gross, net
                            )))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(t.warning)
                                    .child(run.template_note.clone()),
                            ),
                    )
                    .when_some(run.status.next(), |el, next| {
                        el.child(
                            div()
                                .id(("pay-adv", idx))
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(t.accent)
                                .text_xs()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(0xFFFFFF))
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.send(DbCommand::AdvancePayrollRun {
                                        actor_role: this.active_role,
                                        run_id: rid.clone(),
                                    });
                                    cx.notify();
                                }))
                                .child(format!("Advance → {}", next.label())),
                        )
                    }),
            ),
        );
    }

    let mut items = div().flex().flex_col().gap_1();
    for item in &app.snapshot.payroll_items {
        let fmt = |m: i64| Money::new(m, item.currency).format_display(app.redact_compensation);
        items = items.child(
            div()
                .px_3()
                .py(t.row_py)
                .rounded_md()
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .flex_row()
                .justify_between()
                .text_xs()
                .child(
                    div()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(format!("{} ({})", item.employee_name, item.employee_number)),
                )
                .child(div().text_color(t.text_secondary).child(format!(
                    "Gross {}  |  Tax {}  |  Ded {}  |  Net {}",
                    fmt(item.gross_minor),
                    fmt(item.tax_minor),
                    fmt(item.deduction_minor),
                    fmt(item.net_minor)
                ))),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(section_title(t, "Compensation & Payroll"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(
                            div()
                                .id("pay-bank-csv")
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .border_1()
                                .border_color(t.border)
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.export_bank_csv_now();
                                    cx.notify();
                                }))
                                .child("Export Bank CSV"),
                        )
                        .child(
                            div()
                                .id("pay-pdf")
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(t.accent)
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(rgb(0xFFFFFF))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.export_sample_payslip_pdf();
                                    cx.notify();
                                }))
                                .child("Generate Payslip PDF"),
                        ),
                ),
        )
        .child(runs)
        .child(
            div()
                .text_sm()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(t.text_primary)
                .child("Line Items (Exact Integer Minor Units)"),
        )
        .child(items)
}

/// Module 11: Assets
pub fn render_assets(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut list = div().flex().flex_col().gap_2();
    for (idx, a) in app.snapshot.assets.iter().enumerate() {
        let aid = a.id.clone();
        let val = Money::new(a.value_minor, a.currency).format_display(app.redact_compensation);
        let col = if a.status == "assigned" {
            t.accent
        } else {
            t.success
        };
        list = list.child(
            div()
                .p_3()
                .rounded_md()
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(format!("{} — {}", a.asset_tag, a.name)),
                        )
                        .child(div().text_xs().text_color(t.text_muted).child(format!(
                            "S/N: {} • {} • Warranty: {} • {} • Assigned: {}",
                            a.serial_number,
                            a.condition_note,
                            a.warranty_end.as_deref().unwrap_or("—"),
                            val,
                            a.assigned_to_name.as_deref().unwrap_or("Unassigned")
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(status_pill(a.status.clone(), col))
                        .when(a.status == "assigned", |el| {
                            el.child(
                                div()
                                    .id(("ast-ret", idx))
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(t.border)
                                    .text_xs()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.send(DbCommand::ReturnAsset {
                                            actor_role: this.active_role,
                                            asset_id: aid.clone(),
                                            condition_in: "Good".into(),
                                        });
                                        cx.notify();
                                    }))
                                    .child("Mark Returned"),
                            )
                        }),
                ),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "IT & Workplace Assets"))
        .child(list)
}

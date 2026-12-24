use gpui::{div, prelude::*, rgb, Context, Div};
use supra_core::leave::format_minutes_as_days;
use supra_core::models::LeaveStatus;
use supra_core::Money;

use crate::components::{card, empty_state, kpi_card, parse_hex_color, progress_bar, section_title, status_pill};
use crate::state::SupraApp;
use crate::theme::ThemeTokens;

pub fn render(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let d = &app.snapshot.dashboard;
    let total = d.total_headcount.max(1);

    // KPI row
    let kpis = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_4()
        .child(kpi_card(
            t,
            "TOTAL HEADCOUNT",
            d.total_headcount.to_string(),
            format!("{} active • {} onboarding", d.active_count, d.onboarding_count),
            t.accent,
        ))
        .child(kpi_card(
            t,
            "OPEN ROLES",
            d.open_roles.to_string(),
            format!("{} candidates in pipeline", app.snapshot.applications.len()),
            t.success,
        ))
        .child(kpi_card(
            t,
            "PENDING APPROVALS",
            d.pending_leave_approvals.to_string(),
            format!("{} on leave today", d.on_leave_today),
            t.warning,
        ))
        .child(kpi_card(
            t,
            "ATTENDANCE RATE",
            format!("{}%", d.attendance_rate_pct),
            format!("{} probation • {} expiring docs", d.probation_endings, d.expiring_docs),
            t.text_primary,
        ));

    // Department headcount & budget chart
    let mut dept_bars = div().flex().flex_col().gap_3();
    for row in &d.dept_breakdown {
        let pct = (row.count * 100) / total;
        let col = rgb(parse_hex_color(&row.color_hex));
        let budget = Money::usd_cents(row.budget_minor).format_display(app.redact_compensation);
        dept_bars = dept_bars.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .text_xs()
                        .child(div().font_weight(gpui::FontWeight::MEDIUM).text_color(t.text_primary).child(row.department.clone()))
                        .child(
                            div()
                                .text_color(t.text_muted)
                                .child(format!("{} people • {budget}/yr", row.count)),
                        ),
                )
                .child(progress_bar(t, pct, col)),
        );
    }

    // Needs Attention approval queue
    let pending_leaves: Vec<_> = app
        .snapshot
        .leave_requests
        .iter()
        .filter(|lr| lr.status == LeaveStatus::Pending)
        .collect();

    let mut queue = div().flex().flex_col().gap_2();
    if pending_leaves.is_empty() {
        queue = queue.child(empty_state(
            t,
            "All caught up",
            "No pending leave approvals require attention right now.",
        ));
    } else {
        for (idx, lr) in pending_leaves.iter().enumerate() {
            let rid_approve = lr.id.clone();
            let rid_reject = lr.id.clone();
            queue = queue.child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(t.bg_elevated)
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
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child(lr.employee_name.clone()),
                                    )
                                    .when(lr.overlap_warning, |el| {
                                        el.child(status_pill("Overlap", t.danger))
                                    }),
                            )
                            .child(
                                div().text_xs().text_color(t.text_muted).child(format!(
                                    "{} • {} → {} ({})",
                                    lr.leave_type_name,
                                    lr.start_date,
                                    lr.end_date,
                                    format_minutes_as_days(lr.minutes)
                                )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(
                                div()
                                    .id(("dash-app", idx))
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(t.success)
                                    .text_xs()
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(rgb(0xFFFFFF))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.decide_leave(rid_approve.clone(), LeaveStatus::Approved);
                                        cx.notify();
                                    }))
                                    .child("Approve"),
                            )
                            .child(
                                div()
                                    .id(("dash-rej", idx))
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(t.danger)
                                    .text_xs()
                                    .text_color(t.danger)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.decide_leave(rid_reject.clone(), LeaveStatus::Rejected);
                                        cx.notify();
                                    }))
                                    .child("Reject"),
                            ),
                    ),
            );
        }
    }

    div()
        .flex()
        .flex_col()
        .gap_5()
        .child(section_title(t, "Executive Overview"))
        .child(kpis)
        .child(
            div()
                .flex()
                .flex_row()
                .gap_4()
                .child(
                    card(t)
                        .flex_1()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("Headcount & Annualized Budget by Department"),
                        )
                        .child(dept_bars),
                )
                .child(
                    card(t)
                        .flex_1()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child("Needs Attention — Approval Queue"),
                        )
                        .child(queue),
                ),
        )
}

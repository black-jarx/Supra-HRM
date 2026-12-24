use gpui::{div, prelude::*, rgb, Context, Div};
use supra_core::commands::DbCommand;
use supra_core::leave::format_minutes_as_days;
use supra_core::models::LeaveStatus;

use crate::components::{card, empty_state, progress_bar, section_title, status_pill};
use crate::state::SupraApp;
use crate::theme::ThemeTokens;

/// Module 4: Onboarding & Offboarding
pub fn render_lifecycle(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let total = app.snapshot.tasks.len().max(1) as i64;
    let done = app.snapshot.tasks.iter().filter(|tk| tk.completed).count() as i64;
    let pct = (done * 100) / total;

    let mut list = div().flex().flex_col().gap_2();
    if app.snapshot.tasks.is_empty() {
        list = list.child(empty_state(
            t,
            "No lifecycle tasks",
            "Create onboarding or offboarding tasks for new hires and exits.",
        ));
    } else {
        for (i, tk) in app.snapshot.tasks.iter().enumerate() {
            let tid = tk.id.clone();
            let next_done = !tk.completed;
            list = list.child(
                div()
                    .id(("task-row", i))
                    .p_3()
                    .rounded_md()
                    .bg(t.bg_surface)
                    .border_1()
                    .border_color(t.border)
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.send(DbCommand::ToggleTask {
                            actor_role: this.active_role,
                            task_id: tid.clone(),
                            completed: next_done,
                        });
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .child(format!(
                                        "{} {}",
                                        if tk.completed { "☑" } else { "☐" },
                                        tk.title
                                    )),
                            )
                            .child(div().text_xs().text_color(t.text_muted).child(format!(
                                "{} • Owner: {} • Due: {}",
                                tk.employee_name, tk.owner_role, tk.due_date
                            ))),
                    )
                    .child(status_pill(
                        tk.kind.to_uppercase(),
                        if tk.kind == "onboarding" {
                            t.accent
                        } else {
                            t.warning
                        },
                    )),
            );
        }
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Onboarding & Offboarding Checklists"))
        .child(
            card(t)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .text_sm()
                        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(t.text_primary).child("Checklist Progress"))
                        .child(div().text_color(t.text_muted).child(format!("{done}/{} completed ({pct}%)", app.snapshot.tasks.len()))),
                )
                .child(progress_bar(t, pct, t.success)),
        )
        .child(list)
}

/// Module 5: Attendance & Shifts
pub fn render_attendance(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let first_emp = app
        .snapshot
        .employees
        .first()
        .map(|e| e.id.clone())
        .unwrap_or_else(|| "emp-001".to_string());
    let emp_in = first_emp.clone();
    let emp_out = first_emp;

    let toolbar = div()
        .flex()
        .flex_row()
        .gap_2()
        .child(
            div()
                .id("att-clock-in")
                .px_3()
                .py_1()
                .rounded_md()
                .bg(t.success)
                .text_xs()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(rgb(0xFFFFFF))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
                    let hhmm = chrono::Utc::now().format("%H:%M").to_string();
                    this.send(DbCommand::ClockIn {
                        actor_role: this.active_role,
                        employee_id: emp_in.clone(),
                        work_date: today,
                        time_hhmm: hhmm,
                    });
                    cx.notify();
                }))
                .child("Clock In"),
        )
        .child(
            div()
                .id("att-clock-out")
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(t.border)
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
                    let hhmm = chrono::Utc::now().format("%H:%M").to_string();
                    this.send(DbCommand::ClockOut {
                        actor_role: this.active_role,
                        employee_id: emp_out.clone(),
                        work_date: today,
                        time_hhmm: hhmm,
                    });
                    cx.notify();
                }))
                .child("Clock Out"),
        )
        .child(
            div()
                .id("att-export-csv")
                .px_3()
                .py_1()
                .rounded_md()
                .bg(t.accent)
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(rgb(0xFFFFFF))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.export_timesheets_csv_now();
                    cx.notify();
                }))
                .child("Export Timesheet CSV"),
        );

    let mut rows = div().flex().flex_col().gap_1();
    for a in &app.snapshot.attendance {
        rows = rows.child(
            div()
                .px_3()
                .py(t.row_py)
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
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(t.text_primary)
                                .child(format!("{} — {}", a.work_date, a.employee_name)),
                        )
                        .child(div().text_xs().text_color(t.text_muted).child(format!(
                            "In: {}  •  Out: {}  •  Worked: {}m  •  OT: {}m",
                            a.clock_in.as_deref().unwrap_or("—"),
                            a.clock_out.as_deref().unwrap_or("Active"),
                            a.worked_minutes,
                            a.overtime_minutes
                        ))),
                )
                .child(status_pill(
                    if a.late_flag { "Late" } else { "On Time" },
                    if a.late_flag { t.warning } else { t.success },
                )),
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
                .child(section_title(t, "Attendance & Shifts"))
                .child(toolbar),
        )
        .child(rows)
}

/// Module 6: Leave Management
pub fn render_leave(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut requests = div().flex().flex_col().gap_2();
    for (idx, lr) in app.snapshot.leave_requests.iter().enumerate() {
        let rid_ok = lr.id.clone();
        let rid_no = lr.id.clone();
        let st_col = match lr.status {
            LeaveStatus::Approved => t.success,
            LeaveStatus::Pending => t.warning,
            LeaveStatus::Rejected | LeaveStatus::Cancelled => t.danger,
        };
        requests = requests.child(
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
                                    el.child(status_pill("Overlap Warning", t.danger))
                                }),
                        )
                        .child(div().text_xs().text_color(t.text_muted).child(format!(
                            "{} • {} → {} ({}) • {}",
                            lr.leave_type_name,
                            lr.start_date,
                            lr.end_date,
                            format_minutes_as_days(lr.minutes),
                            lr.reason
                        ))),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(status_pill(lr.status.label(), st_col))
                        .when(lr.status == LeaveStatus::Pending, |el| {
                            el.child(
                                div()
                                    .id(("lv-app", idx))
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .bg(t.success)
                                    .text_xs()
                                    .text_color(rgb(0xFFFFFF))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.decide_leave(rid_ok.clone(), LeaveStatus::Approved);
                                        cx.notify();
                                    }))
                                    .child("Approve"),
                            )
                            .child(
                                div()
                                    .id(("lv-rej", idx))
                                    .px_2()
                                    .py_1()
                                    .rounded_md()
                                    .border_1()
                                    .border_color(t.danger)
                                    .text_xs()
                                    .text_color(t.danger)
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.decide_leave(rid_no.clone(), LeaveStatus::Rejected);
                                        cx.notify();
                                    }))
                                    .child("Reject"),
                            )
                        }),
                ),
        );
    }

    let mut balances = div().flex().flex_col().gap_1();
    for b in &app.snapshot.leave_balances {
        balances = balances.child(
            div().text_xs().text_color(t.text_secondary).child(format!(
                "{} — {}: {} remaining (accrued {}, used {}, carryover {})",
                b.employee_name,
                b.leave_type_name,
                format_minutes_as_days(b.remaining_minutes()),
                format_minutes_as_days(b.accrued_minutes),
                format_minutes_as_days(b.used_minutes),
                format_minutes_as_days(b.carryover_minutes),
            )),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Leave Management & Balance Ledger"))
        .child(requests)
        .child(
            card(t)
                .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).text_color(t.text_primary).child("2026 Integer-Minute Balance Ledger"))
                .child(balances),
        )
}

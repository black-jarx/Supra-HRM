use gpui::{div, prelude::*, px, Context, Div};
use supra_core::models::{Employee, EmployeeStatus};
use supra_core::Money;

use crate::components::{avatar, card, empty_state, section_title, status_pill};
use crate::state::{InspectorTab, SupraApp};
use crate::theme::ThemeTokens;

pub fn render(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut dept_chips = div().flex().flex_row().flex_wrap().gap_2();
    let all_active = app.dept_filter.is_none();
    dept_chips = dept_chips.child(
        div()
            .id("dept-all")
            .px_3()
            .py_1()
            .rounded_full()
            .border_1()
            .border_color(if all_active { t.accent } else { t.border })
            .bg(if all_active { t.accent_soft } else { t.bg_surface })
            .text_xs()
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.dept_filter = None;
                cx.notify();
            }))
            .child("All Departments"),
    );

    for (i, d) in app.snapshot.departments.iter().enumerate() {
        let did = d.id.clone();
        let active = app.dept_filter.as_deref() == Some(d.id.as_str());
        dept_chips = dept_chips.child(
            div()
                .id(("dept-chip", i))
                .px_3()
                .py_1()
                .rounded_full()
                .border_1()
                .border_color(if active { t.accent } else { t.border })
                .bg(if active { t.accent_soft } else { t.bg_surface })
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.dept_filter = Some(did.clone());
                    cx.notify();
                }))
                .child(d.name.clone()),
        );
    }

    let employees: Vec<&Employee> = app
        .snapshot
        .employees
        .iter()
        .filter(|e| {
            app.dept_filter
                .as_deref()
                .map(|id| e.department_id == id)
                .unwrap_or(true)
        })
        .collect();

    let header_actions = div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .child(
            div()
                .id("dir-toggle-view")
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(t.border)
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.directory_card_view = !this.directory_card_view;
                    cx.notify();
                }))
                .child(if app.directory_card_view {
                    "List View"
                } else {
                    "Card View"
                }),
        )
        .child(
            div()
                .id("dir-export-csv")
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(t.border)
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.export_employees_csv_now();
                    cx.notify();
                }))
                .child("Export CSV"),
        )
        .child(
            div()
                .id("dir-export-xlsx")
                .px_3()
                .py_1()
                .rounded_md()
                .bg(t.accent)
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(gpui::rgb(0xFFFFFF))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.export_employees_xlsx_now();
                    cx.notify();
                }))
                .child("Export XLSX"),
        );

    let list_content: Div = if employees.is_empty() {
        empty_state(
            t,
            "No employees found",
            "Start with --seed-demo or adjust the department filter.",
        )
    } else if app.directory_card_view {
        let mut grid = div().flex().flex_row().flex_wrap().gap_3();
        for (i, e) in employees.iter().enumerate() {
            let eid = e.id.clone();
            let salary = Money::new(e.salary_minor, e.currency).format_display(app.redact_compensation);
            grid = grid.child(
                div()
                    .id(("emp-card", i))
                    .w(px(260.0))
                    .p_4()
                    .rounded_lg()
                    .bg(t.bg_surface)
                    .border_1()
                    .border_color(t.border)
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected_employee_id = Some(eid.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(avatar(e.initials(), 0x2563EB))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child(e.full_name()),
                                    )
                                    .child(div().text_xs().text_color(t.text_muted).child(e.job_title.clone())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .items_center()
                            .child(status_pill(e.status.label(), status_color(t, e.status)))
                            .child(div().text_xs().text_color(t.text_secondary).child(salary)),
                    ),
            );
        }
        grid
    } else {
        let mut table = div().flex().flex_col().gap_1();
        for (i, e) in employees.iter().enumerate() {
            let eid = e.id.clone();
            let selected = app.selected_employee_id.as_deref() == Some(e.id.as_str());
            let salary = Money::new(e.salary_minor, e.currency).format_display(app.redact_compensation);
            table = table.child(
                div()
                    .id(("emp-row", i))
                    .px_3()
                    .py(t.row_py)
                    .rounded_md()
                    .border_1()
                    .border_color(if selected { t.accent } else { t.border })
                    .bg(if selected { t.accent_soft } else { t.bg_surface })
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected_employee_id = Some(eid.clone());
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(avatar(e.initials(), 0x2563EB))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child(format!("{} ({})", e.full_name(), e.employee_number)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(t.text_muted)
                                            .child(format!("{} • {} • {}", e.job_title, e.department_name, e.location_name)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_4()
                            .child(div().text_xs().text_color(t.text_secondary).child(salary))
                            .child(status_pill(e.status.label(), status_color(t, e.status))),
                    ),
            );
        }
        table
    };

    let selected_emp = app
        .selected_employee_id
        .as_deref()
        .and_then(|id| app.snapshot.employees.iter().find(|e| e.id == id));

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
                .child(section_title(t, format!("Employee Directory ({})", employees.len())))
                .child(header_actions),
        )
        .child(dept_chips)
        .child(
            div()
                .flex()
                .flex_row()
                .gap_4()
                .child(div().flex_1().min_w_0().child(list_content))
                .when_some(selected_emp, |el, emp| {
                    el.child(render_inspector(app, emp, t, cx))
                }),
        )
}

fn render_inspector(
    app: &SupraApp,
    emp: &Employee,
    t: &ThemeTokens,
    cx: &mut Context<SupraApp>,
) -> Div {
    let mut tabs = div().flex().flex_row().flex_wrap().gap_1();
    for (idx, tab) in InspectorTab::ALL.iter().enumerate() {
        let tb = *tab;
        let active = app.inspector_tab == tb;
        tabs = tabs.child(
            div()
                .id(("insp-tab", idx))
                .px_2()
                .py_1()
                .rounded_md()
                .text_xs()
                .cursor_pointer()
                .bg(if active { t.accent_soft } else { t.bg_elevated })
                .text_color(if active { t.accent } else { t.text_muted })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.inspector_tab = tb;
                    cx.notify();
                }))
                .child(tb.label()),
        );
    }

    let content = match app.inspector_tab {
        InspectorTab::Overview => div()
            .flex()
            .flex_col()
            .gap_2()
            .text_sm()
            .child(div().text_color(t.text_secondary).child(format!("Email: {}", emp.email)))
            .child(div().text_color(t.text_secondary).child(format!("Phone: {}", emp.phone)))
            .child(div().text_color(t.text_secondary).child(format!("Location: {}", emp.location_name)))
            .child(div().text_color(t.text_secondary).child(format!("Hired: {}", emp.hire_date)))
            .child(
                div().text_color(t.text_secondary).child(format!(
                    "Annual Salary: {}",
                    Money::new(emp.salary_minor, emp.currency).format_display(app.redact_compensation)
                )),
            ),
        InspectorTab::CompHistory => {
            let mut c = div().flex().flex_col().gap_2();
            for rec in app
                .snapshot
                .compensation_history
                .iter()
                .filter(|r| r.employee_id == emp.id)
            {
                c = c.child(
                    div().text_xs().text_color(t.text_secondary).child(format!(
                        "{}: {} ({})",
                        rec.effective_date,
                        Money::new(rec.salary_minor, rec.currency).format_display(app.redact_compensation),
                        rec.reason
                    )),
                );
            }
            c
        }
        InspectorTab::Reporting => div().text_sm().text_color(t.text_secondary).child(format!(
            "Reports to: {}",
            emp.manager_name.as_deref().unwrap_or("Top-level Executive")
        )),
        InspectorTab::Assets => {
            let mut c = div().flex().flex_col().gap_1();
            for a in app
                .snapshot
                .assets
                .iter()
                .filter(|a| a.assigned_to_id.as_deref() == Some(emp.id.as_str()))
            {
                c = c.child(
                    div()
                        .text_xs()
                        .text_color(t.text_secondary)
                        .child(format!("{} — {} ({})", a.asset_tag, a.name, a.serial_number)),
                );
            }
            c
        }
        _ => div()
            .text_xs()
            .text_color(t.text_muted)
            .child(format!("Filtered {} records linked to {}.", app.inspector_tab.label(), emp.full_name())),
    };

    card(t)
        .w(px(340.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(t.text_primary)
                        .child(emp.full_name()),
                )
                .child(
                    div()
                        .id("close-inspector")
                        .text_xs()
                        .cursor_pointer()
                        .text_color(t.text_muted)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.selected_employee_id = None;
                            cx.notify();
                        }))
                        .child("✕"),
                ),
        )
        .child(tabs)
        .child(content)
}

fn status_color(t: &ThemeTokens, status: EmployeeStatus) -> gpui::Rgba {
    match status {
        EmployeeStatus::Active => t.success,
        EmployeeStatus::Onboarding => t.accent,
        EmployeeStatus::OnLeave => t.warning,
        EmployeeStatus::Offboarding | EmployeeStatus::Terminated => t.danger,
    }
}

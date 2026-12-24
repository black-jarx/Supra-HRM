use gpui::{div, prelude::*, px, Context, Div, SharedString};
use supra_core::models::Employee;

use crate::components::{avatar, empty_state, section_title, status_pill};
use crate::state::SupraApp;
use crate::theme::ThemeTokens;

pub fn render(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let roots: Vec<&Employee> = app
        .snapshot
        .employees
        .iter()
        .filter(|e| e.manager_id.is_none())
        .collect();

    if roots.is_empty() {
        return div().flex().flex_col().gap_4().child(section_title(t, "Org Chart")).child(
            empty_state(
                t,
                "No hierarchy yet",
                "Assign manager relationships in Employee Directory to populate the org tree.",
            ),
        );
    }

    let mut tree = div().flex().flex_col().gap_2();
    let mut seq = 0_usize;
    for root in roots {
        tree = render_node(app, root, 0, &mut seq, t, cx, tree);
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Organization Chart"))
        .child(
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child("Derived live from manager_id. Click any manager node to collapse or expand direct reports."),
        )
        .child(tree)
}

fn render_node(
    app: &SupraApp,
    emp: &Employee,
    depth: usize,
    seq: &mut usize,
    t: &ThemeTokens,
    cx: &mut Context<SupraApp>,
    mut out: Div,
) -> Div {
    let reports: Vec<&Employee> = app
        .snapshot
        .employees
        .iter()
        .filter(|e| e.manager_id.as_deref() == Some(emp.id.as_str()))
        .collect();
    let collapsed = app.collapsed_org_nodes.contains(&emp.id);
    let my_id = emp.id.clone();
    let my_seq = *seq;
    *seq += 1;

    let indent = px((depth as f32) * 32.0);
    let marker = if reports.is_empty() {
        "•"
    } else if collapsed {
        "▸"
    } else {
        "▾"
    };

    let node = div()
        .pl(indent)
        .child(
            div()
                .id(("org-node", my_seq))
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
                    if this.collapsed_org_nodes.contains(&my_id) {
                        this.collapsed_org_nodes.remove(&my_id);
                    } else {
                        this.collapsed_org_nodes.insert(my_id.clone());
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_3()
                        .child(div().text_xs().text_color(t.text_muted).child(marker))
                        .child(avatar(emp.initials(), 0x6366F1))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(t.text_primary)
                                        .child(SharedString::from(emp.full_name())),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child(format!("{} • {}", emp.job_title, emp.department_name)),
                                ),
                        ),
                )
                .when(!reports.is_empty(), |el| {
                    el.child(status_pill(format!("{} reports", reports.len()), t.accent))
                }),
        );

    out = out.child(node);

    if !collapsed && depth < 6 {
        for r in reports {
            out = render_node(app, r, depth + 1, seq, t, cx, out);
        }
    }
    out
}

use gpui::{div, prelude::*, px, rgb, Context, Div};
use supra_core::commands::DbCommand;
use supra_core::models::ApplicationStage;
use supra_core::Role;

use crate::components::{card, progress_bar, section_title, status_pill};
use crate::state::SupraApp;
use crate::theme::ThemeTokens;

/// Module 8: Recruiting (ATS) Kanban Board
pub fn render_recruiting(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut board = div().flex().flex_row().gap_3();
    let mut btn_seq = 0_usize;

    for stage in ApplicationStage::KANBAN {
        let cards: Vec<_> = app
            .snapshot
            .applications
            .iter()
            .filter(|a| a.stage == stage)
            .collect();

        let mut col = div()
            .flex_1()
            .min_w(px(200.0))
            .p_3()
            .rounded_lg()
            .bg(t.bg_surface)
            .border_1()
            .border_color(t.border)
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(t.text_primary)
                            .child(stage.label()),
                    )
                    .child(status_pill(cards.len().to_string(), t.accent)),
            );

        for c in cards {
            let aid_next = c.id.clone();
            let aid_hire = c.id.clone();
            let seq_n = btn_seq;
            btn_seq += 1;
            let seq_h = btn_seq;
            btn_seq += 1;

            col = col.child(
                div()
                    .p_3()
                    .rounded_md()
                    .bg(t.bg_elevated)
                    .border_1()
                    .border_color(t.border)
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(t.text_primary)
                            .child(c.candidate_name.clone()),
                    )
                    .child(div().text_xs().text_color(t.text_muted).child(c.job_title.clone()))
                    .child(
                        div()
                            .text_xs()
                            .text_color(t.text_secondary)
                            .child(format!("Source: {} • Rating: {}", c.source, c.rating.map(|r| format!("{r}/5")).unwrap_or_else(|| "—".into()))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_1()
                            .when_some(c.stage.next(), |el, nxt| {
                                el.child(
                                    div()
                                        .id(("ats-mv", seq_n))
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .border_1()
                                        .border_color(t.border)
                                        .text_xs()
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.move_application(aid_next.clone(), nxt);
                                            cx.notify();
                                        }))
                                        .child(format!("→ {}", nxt.label())),
                                )
                            })
                            .when(c.stage == ApplicationStage::Offer, |el| {
                                el.child(
                                    div()
                                        .id(("ats-hire", seq_h))
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .bg(t.success)
                                        .text_xs()
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(rgb(0xFFFFFF))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.hire_candidate(aid_hire.clone());
                                            cx.notify();
                                        }))
                                        .child("Hire"),
                                )
                            }),
                    ),
            );
        }

        board = board.child(col);
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Recruiting (ATS) Pipeline"))
        .child(board)
}

/// Module 9: Performance & OKRs
pub fn render_performance(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut goals = div().flex().flex_col().gap_2();
    for (idx, g) in app.snapshot.goals.iter().enumerate() {
        let gid = g.id.clone();
        let next_pct = (g.progress_pct + 10).min(100);
        let col = if g.progress_pct >= 65 {
            t.success
        } else {
            t.warning
        };
        goals = goals.child(
            card(t)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .items_center()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(format!("{} — {}", g.title, g.employee_name)),
                        )
                        .child(
                            div()
                                .id(("goal-bump", idx))
                                .px_2()
                                .py_1()
                                .rounded_md()
                                .border_1()
                                .border_color(t.border)
                                .text_xs()
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.send(DbCommand::UpdateGoalProgress {
                                        actor_role: this.active_role,
                                        goal_id: gid.clone(),
                                        progress_pct: next_pct,
                                    });
                                    cx.notify();
                                }))
                                .child(format!("{}% (+10%)", g.progress_pct)),
                        ),
                )
                .child(progress_bar(t, g.progress_pct, col)),
        );
    }

    let mut revs = div().flex().flex_col().gap_2();
    for r in &app.snapshot.reviews {
        revs = revs.child(
            div()
                .p_3()
                .rounded_md()
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .flex_row()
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
                                .child(format!("{} ({})", r.employee_name, r.cycle_name)),
                        )
                        .child(div().text_xs().text_color(t.text_muted).child(r.summary.clone())),
                )
                .child(status_pill(r.status.clone(), t.accent)),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Performance Reviews & OKRs"))
        .child(goals)
        .child(revs)
}

/// Module 10: Documents & Policies
pub fn render_docs(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let actor_emp = app
        .snapshot
        .employees
        .first()
        .map(|e| e.id.clone())
        .unwrap_or_else(|| "emp-001".to_string());

    let mut docs = div().flex().flex_col().gap_2();
    for (idx, d) in app.snapshot.documents.iter().enumerate() {
        let did = d.id.clone();
        let emp = actor_emp.clone();
        docs = docs.child(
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
                                .child(format!("{} (v{})", d.title, d.version_tag)),
                        )
                        .child(div().text_xs().text_color(t.text_muted).child(format!(
                            "Category: {} • Expires: {} • Acknowledgments: {}",
                            d.category,
                            d.expires_on.as_deref().unwrap_or("Never"),
                            d.ack_count
                        ))),
                )
                .when(d.requires_ack, |el| {
                    el.child(
                        div()
                            .id(("doc-ack", idx))
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(t.accent)
                            .text_xs()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(rgb(0xFFFFFF))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.send(DbCommand::AcknowledgePolicy {
                                    actor_role: this.active_role,
                                    document_id: did.clone(),
                                    employee_id: emp.clone(),
                                });
                                cx.notify();
                            }))
                            .child("Acknowledge"),
                    )
                }),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Documents Vault & Policy Acknowledgments"))
        .child(docs)
}

/// Module 12: Announcements, RBAC Switcher, Backup & Audit Logs
pub fn render_settings(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let mut roles_row = div().flex().flex_row().flex_wrap().gap_2();
    for (idx, role) in Role::ALL.iter().enumerate() {
        let r = *role;
        let active = app.active_role == r;
        roles_row = roles_row.child(
            div()
                .id(("role-btn", idx))
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(if active { t.accent } else { t.border })
                .bg(if active { t.accent_soft } else { t.bg_elevated })
                .text_xs()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.active_role = r;
                    cx.notify();
                }))
                .child(r.label()),
        );
    }

    let mut anns = div().flex().flex_col().gap_2();
    for a in &app.snapshot.announcements {
        anns = anns.child(
            card(t)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .child(a.title.clone()),
                        )
                        .when(a.pinned, |el| el.child(status_pill("Pinned", t.accent))),
                )
                .child(div().text_xs().text_color(t.text_secondary).child(a.body.clone()))
                .child(div().text_xs().text_color(t.text_muted).child(format!("By {}", a.author))),
        );
    }

    let mut logs = div().flex().flex_col().gap_1();
    for log in app.snapshot.audit_logs.iter().take(20) {
        logs = logs.child(
            div()
                .px_3()
                .py_1()
                .rounded_md()
                .bg(t.bg_elevated)
                .text_xs()
                .flex()
                .flex_row()
                .justify_between()
                .child(
                    div()
                        .text_color(t.text_primary)
                        .child(format!("[{}] {} — {}", log.action, log.actor_role, log.summary)),
                )
                .child(div().text_color(t.text_muted).child(log.created_at.clone())),
        );
    }

    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(section_title(t, "Announcements, RBAC, Backup & Audit Log"))
        .child(
            card(t)
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("Active Local RBAC Role (Enforced on All Mutations & Exports)"),
                )
                .child(roles_row)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(t.text_muted)
                                .child(format!("Database: {}", app.snapshot.db_path)),
                        )
                        .child(
                            div()
                                .id("set-backup")
                                .px_3()
                                .py_1()
                                .rounded_md()
                                .bg(t.accent)
                                .text_xs()
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(rgb(0xFFFFFF))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.trigger_backup();
                                    cx.notify();
                                }))
                                .child("Run Atomic SQLite Backup"),
                        ),
                ),
        )
        .child(anns)
        .child(
            card(t)
                .child(div().text_sm().font_weight(gpui::FontWeight::SEMIBOLD).text_color(t.text_primary).child("Immutable Audit Trail (Latest 20)"))
                .child(logs),
        )
}

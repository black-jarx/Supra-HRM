use gpui::{div, prelude::*, px, rgb, rgba, Context, Div, Render, SharedString, Window};

use crate::components::status_pill;
use crate::state::{NavSection, SupraApp};
use crate::theme::{Density, ThemeMode, ThemeTokens};
use crate::views::{dashboard, directory, finance, operations, org_chart, talent};
use crate::{
    DismissOverlay, TogglePalette, ToggleRedaction, ToggleShortcuts, ToggleSidebar, ToggleTheme,
};

impl Render for SupraApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.tokens();
        let active = self.active_section;

        let sidebar = render_sidebar(self, &t, cx);
        let topbar = render_topbar(self, &t, cx);

        let body: Div = match active {
            NavSection::Dashboard => dashboard::render(self, &t, cx),
            NavSection::Directory => directory::render(self, &t, cx),
            NavSection::OrgChart => org_chart::render(self, &t, cx),
            NavSection::Lifecycle => operations::render_lifecycle(self, &t, cx),
            NavSection::Attendance => operations::render_attendance(self, &t, cx),
            NavSection::Leave => operations::render_leave(self, &t, cx),
            NavSection::Payroll => finance::render_payroll(self, &t, cx),
            NavSection::Recruiting => talent::render_recruiting(self, &t, cx),
            NavSection::Performance => talent::render_performance(self, &t, cx),
            NavSection::Docs => talent::render_docs(self, &t, cx),
            NavSection::Assets => finance::render_assets(self, &t, cx),
            NavSection::Settings => talent::render_settings(self, &t, cx),
        };

        div()
            .relative()
            .w_full()
            .h_full()
            .flex()
            .flex_row()
            .bg(t.bg_app)
            .text_color(t.text_primary)
            .on_action(cx.listener(|this, _: &TogglePalette, _, cx| {
                this.command_palette_open = !this.command_palette_open;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| {
                this.sidebar_collapsed = !this.sidebar_collapsed;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleRedaction, _, cx| {
                this.redact_compensation = !this.redact_compensation;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleTheme, _, cx| {
                this.theme_mode = match this.theme_mode {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &ToggleShortcuts, _, cx| {
                this.shortcuts_modal_open = !this.shortcuts_modal_open;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &DismissOverlay, _, cx| {
                this.command_palette_open = false;
                this.shortcuts_modal_open = false;
                this.selected_employee_id = None;
                cx.notify();
            }))
            .child(sidebar)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(topbar)
                    .child(
                        div()
                            .id("main-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p_6()
                            .child(body),
                    ),
            )
            .when_some(self.toast.clone(), |el, toast| {
                let bg = if toast.is_error { t.danger } else { t.success };
                el.child(
                    div()
                        .id("toast-banner")
                        .absolute()
                        .bottom(px(20.0))
                        .right(px(24.0))
                        .px_4()
                        .py_2()
                        .rounded_md()
                        .bg(bg)
                        .text_sm()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(rgb(0xFFFFFF))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toast = None;
                            cx.notify();
                        }))
                        .child(toast.message),
                )
            })
            .when(self.command_palette_open, |el| {
                el.child(render_command_palette(self, &t, cx))
            })
            .when(self.shortcuts_modal_open, |el| {
                el.child(render_shortcuts_modal(&t, cx))
            })
    }
}

fn render_sidebar(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let width = if app.sidebar_collapsed {
        px(64.0)
    } else {
        px(236.0)
    };
    let pending = app.snapshot.dashboard.pending_leave_approvals;
    let expiring = app.snapshot.dashboard.expiring_docs;

    let mut nav = div().flex_1().flex().flex_col().gap_1().px_2().py_3();
    for (idx, section) in NavSection::ALL.iter().enumerate() {
        let sec = *section;
        let selected = app.active_section == sec;
        let badge = match sec {
            NavSection::Leave if pending > 0 => Some((pending.to_string(), t.warning)),
            NavSection::Docs if expiring > 0 => Some((expiring.to_string(), t.danger)),
            _ => None,
        };

        let item = div()
            .id(("nav-item", idx))
            .px_3()
            .py_2()
            .rounded_md()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .when(selected, |d| d.bg(t.accent_soft).text_color(t.accent))
            .when(!selected, |d| d.text_color(t.text_secondary))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.active_section = sec;
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(div().text_sm().child(sec.short_icon()))
                    .when(!app.sidebar_collapsed, |d| {
                        d.child(div().text_sm().font_weight(gpui::FontWeight::MEDIUM).child(sec.label()))
                    }),
            )
            .when(!app.sidebar_collapsed, |d| {
                d.when_some(badge, |d2, (txt, col)| d2.child(status_pill(txt, col)))
            });

        nav = nav.child(item);
    }

    div()
        .w(width)
        .h_full()
        .bg(t.bg_sidebar)
        .border_r_1()
        .border_color(t.border)
        .flex()
        .flex_col()
        .child(
            div()
                .px_4()
                .py_4()
                .border_b_1()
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
                                .text_base()
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .child(if app.sidebar_collapsed {
                                    "S"
                                } else {
                                    "Supra HRM"
                                }),
                        )
                        .when(!app.sidebar_collapsed, |d| {
                            d.child(
                                div()
                                    .text_xs()
                                    .text_color(t.text_muted)
                                    .child(SharedString::from(app.snapshot.org_name.clone())),
                            )
                        }),
                ),
        )
        .child(nav)
        .when(!app.sidebar_collapsed, |d| {
            d.child(
                div()
                    .p_3()
                    .border_t_1()
                    .border_color(t.border)
                    .text_xs()
                    .text_color(t.text_muted)
                    .child(format!("Role: {}", app.active_role.label())),
            )
        })
}

fn render_topbar(app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> Div {
    let db_label = if app.snapshot.db_healthy {
        "SQLite WAL • OK"
    } else {
        "SQLite • Check"
    };
    let db_color = if app.snapshot.db_healthy {
        t.success
    } else {
        t.warning
    };

    div()
        .h(px(56.0))
        .px_5()
        .bg(t.bg_surface)
        .border_b_1()
        .border_color(t.border)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .id("btn-sidebar")
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .border_1()
                        .border_color(t.border)
                        .text_xs()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.sidebar_collapsed = !this.sidebar_collapsed;
                            cx.notify();
                        }))
                        .child("≡"),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child(app.active_section.label()),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("btn-palette")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(t.bg_elevated)
                        .border_1()
                        .border_color(t.border)
                        .text_xs()
                        .text_color(t.text_muted)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.command_palette_open = true;
                            cx.notify();
                        }))
                        .child("⌘K Command Palette"),
                )
                .child(
                    div()
                        .id("btn-redact")
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .border_1()
                        .border_color(if app.redact_compensation {
                            t.warning
                        } else {
                            t.border
                        })
                        .text_xs()
                        .text_color(if app.redact_compensation {
                            t.warning
                        } else {
                            t.text_secondary
                        })
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.redact_compensation = !this.redact_compensation;
                            cx.notify();
                        }))
                        .child(if app.redact_compensation {
                            "Comp: Hidden"
                        } else {
                            "Comp: Visible"
                        }),
                )
                .child(
                    div()
                        .id("btn-density")
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .border_1()
                        .border_color(t.border)
                        .text_xs()
                        .text_color(t.text_secondary)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.density = match this.density {
                                Density::Comfortable => Density::Compact,
                                Density::Compact => Density::Comfortable,
                            };
                            cx.notify();
                        }))
                        .child(match app.density {
                            Density::Comfortable => "Comfort",
                            Density::Compact => "Compact",
                        }),
                )
                .child(
                    div()
                        .id("btn-theme")
                        .px_2()
                        .py_1()
                        .rounded_md()
                        .border_1()
                        .border_color(t.border)
                        .text_xs()
                        .text_color(t.text_secondary)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.theme_mode = match this.theme_mode {
                                ThemeMode::Dark => ThemeMode::Light,
                                ThemeMode::Light => ThemeMode::Dark,
                            };
                            cx.notify();
                        }))
                        .child(match app.theme_mode {
                            ThemeMode::Dark => "Light",
                            ThemeMode::Light => "Dark",
                        }),
                )
                .child(
                    div()
                        .id("btn-backup")
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.trigger_backup();
                            cx.notify();
                        }))
                        .child(status_pill(db_label, db_color)),
                ),
        )
}

fn render_command_palette(_app: &SupraApp, t: &ThemeTokens, cx: &mut Context<SupraApp>) -> gpui::Stateful<Div> {
    let actions: &[(&str, &str)] = &[
        ("go_dir", "Go to Employee Directory"),
        ("go_org", "Go to Org Chart"),
        ("go_pay", "Go to Compensation & Payroll"),
        ("go_ats", "Go to Recruiting (ATS)"),
        ("export_csv", "Export Employees CSV"),
        ("export_xlsx", "Export Employees XLSX"),
        ("backup", "Run Atomic SQLite Backup"),
        ("toggle_redact", "Toggle Compensation Redaction"),
        ("toggle_theme", "Toggle Light / Dark Theme"),
    ];

    let mut list = div().flex().flex_col().gap_1();
    for (idx, (code, label)) in actions.iter().enumerate() {
        let code_owned = (*code).to_string();
        list = list.child(
            div()
                .id(("cmd-item", idx))
                .px_3()
                .py_2()
                .rounded_md()
                .cursor_pointer()
                .text_sm()
                .text_color(t.text_primary)
                .bg(t.bg_elevated)
                .on_click(cx.listener(move |this, _, _, cx| {
                    match code_owned.as_str() {
                        "go_dir" => this.active_section = NavSection::Directory,
                        "go_org" => this.active_section = NavSection::OrgChart,
                        "go_pay" => this.active_section = NavSection::Payroll,
                        "go_ats" => this.active_section = NavSection::Recruiting,
                        "export_csv" => this.export_employees_csv_now(),
                        "export_xlsx" => this.export_employees_xlsx_now(),
                        "backup" => this.trigger_backup(),
                        "toggle_redact" => this.redact_compensation = !this.redact_compensation,
                        "toggle_theme" => {
                            this.theme_mode = match this.theme_mode {
                                ThemeMode::Dark => ThemeMode::Light,
                                ThemeMode::Light => ThemeMode::Dark,
                            };
                        }
                        _ => {}
                    }
                    this.command_palette_open = false;
                    cx.notify();
                }))
                .child(*label),
        );
    }

    div()
        .id("palette-backdrop")
        .absolute()
        .inset_0()
        .bg(rgba(0x00000099))
        .flex()
        .items_start()
        .justify_center()
        .pt(px(90.0))
        .on_click(cx.listener(|this, _, _, cx| {
            this.command_palette_open = false;
            cx.notify();
        }))
        .child(
            div()
                .w(px(520.0))
                .p_4()
                .rounded_lg()
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("Command Palette — Instant Actions"),
                )
                .child(list),
        )
}

fn render_shortcuts_modal(t: &ThemeTokens, cx: &mut Context<SupraApp>) -> gpui::Stateful<Div> {
    let rows = [
        ("Ctrl/Cmd + K", "Command Palette"),
        ("Ctrl/Cmd + B", "Toggle Sidebar"),
        ("Ctrl/Cmd + R", "Toggle Compensation Redaction"),
        ("Ctrl + Shift + T", "Toggle Light / Dark Theme"),
        ("?", "Show Keyboard Shortcuts"),
        ("Escape", "Close Palette / Drawer / Modal"),
    ];
    let mut col = div().flex().flex_col().gap_2();
    for (k, v) in rows {
        col = col.child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .text_sm()
                .child(div().font_weight(gpui::FontWeight::SEMIBOLD).text_color(t.accent).child(k))
                .child(div().text_color(t.text_secondary).child(v)),
        );
    }

    div()
        .id("shortcuts-backdrop")
        .absolute()
        .inset_0()
        .bg(rgba(0x00000099))
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(|this, _, _, cx| {
            this.shortcuts_modal_open = false;
            cx.notify();
        }))
        .child(
            div()
                .w(px(420.0))
                .p_5()
                .rounded_lg()
                .bg(t.bg_surface)
                .border_1()
                .border_color(t.border)
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .text_base()
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(t.text_primary)
                        .child("Keyboard Shortcuts"),
                )
                .child(col),
        )
}

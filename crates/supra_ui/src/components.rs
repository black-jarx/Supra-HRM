use gpui::{div, prelude::*, px, rgb, Div, Rgba, SharedString};

use crate::theme::ThemeTokens;

pub fn status_pill(label: impl Into<SharedString>, color: Rgba) -> Div {
    div()
        .px_2()
        .py(px(2.0))
        .rounded_full()
        .border_1()
        .border_color(color)
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(color)
        .child(label.into())
}

pub fn avatar(initials: impl Into<SharedString>, color_hex: u32) -> Div {
    div()
        .w(px(30.0))
        .h(px(30.0))
        .rounded_full()
        .bg(rgb(color_hex))
        .flex()
        .items_center()
        .justify_center()
        .text_xs()
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(0xFFFFFF))
        .child(initials.into())
}

pub fn kpi_card(
    tokens: &ThemeTokens,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    subtitle: impl Into<SharedString>,
    accent: Rgba,
) -> Div {
    div()
        .flex_1()
        .min_w(px(160.0))
        .p(tokens.card_pad)
        .rounded_lg()
        .bg(tokens.bg_surface)
        .border_1()
        .border_color(tokens.border)
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_xs()
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(tokens.text_muted)
                .child(label.into()),
        )
        .child(
            div()
                .text_2xl()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(accent)
                .child(value.into()),
        )
        .child(
            div()
                .text_xs()
                .text_color(tokens.text_secondary)
                .child(subtitle.into()),
        )
}

pub fn card(tokens: &ThemeTokens) -> Div {
    div()
        .p(tokens.card_pad)
        .rounded_lg()
        .bg(tokens.bg_surface)
        .border_1()
        .border_color(tokens.border)
        .flex()
        .flex_col()
        .gap_3()
}

pub fn section_title(tokens: &ThemeTokens, title: impl Into<SharedString>) -> Div {
    div()
        .text_lg()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(tokens.text_primary)
        .child(title.into())
}

pub fn empty_state(
    tokens: &ThemeTokens,
    title: impl Into<SharedString>,
    detail: impl Into<SharedString>,
) -> Div {
    div()
        .p_6()
        .rounded_lg()
        .bg(tokens.bg_surface)
        .border_1()
        .border_color(tokens.border)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .child(
            div()
                .text_base()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(tokens.text_primary)
                .child(title.into()),
        )
        .child(
            div()
                .text_sm()
                .text_color(tokens.text_muted)
                .child(detail.into()),
        )
}

pub fn progress_bar(tokens: &ThemeTokens, pct: i64, color: Rgba) -> Div {
    let clamped = pct.clamp(0, 100) as f32 / 100.0;
    div()
        .w_full()
        .h(px(6.0))
        .rounded_full()
        .bg(tokens.bg_elevated)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(clamped))
                .rounded_full()
                .bg(color),
        )
}

pub fn parse_hex_color(hex: &str) -> u32 {
    let s = hex.trim().trim_start_matches('#');
    u32::from_str_radix(s, 16).unwrap_or(0x3B82F6)
}

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    AnyElement, App, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

/// Settings page: scrolling column with a title, a subtitle and sections.
pub fn page(title: String, subtitle: String, sections: Vec<AnyElement>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .id("settings-scroll")
        .size_full()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_6()
                .p_6()
                .max_w(px(640.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xl()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(theme.muted_foreground)
                                .child(subtitle),
                        ),
                )
                .children(sections),
        )
        .into_any_element()
}

/// A heading above one bordered card holding `rows`, separated by dividers.
pub fn section(heading: String, rows: Vec<AnyElement>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let count = rows.len();
    let mut card = div()
        .flex()
        .flex_col()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background);
    for (i, r) in rows.into_iter().enumerate() {
        card = card.child(r);
        if i + 1 < count {
            card = card.child(div().h(px(1.)).bg(theme.border));
        }
    }
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_sm()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(theme.muted_foreground)
                .child(heading),
        )
        .child(card)
        .into_any_element()
}

/// One setting: label and description on the left, its control on the right.
pub fn row(label: String, description: String, control: impl IntoElement, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .id(SharedString::from(format!("setting-{label}")))
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .px_4()
        .py_3()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(div().child(label))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(description),
                ),
        )
        .child(div().flex_shrink_0().child(control))
        .into_any_element()
}

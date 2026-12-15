use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{App, IntoElement, ParentElement as _, Styled as _, div};

/// Settings page: a title and a stack of labelled rows.
pub fn page(title: String, rows: Vec<gpui_kit::AnyElement>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .child(
            div()
                .text_xl()
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .child(title),
        )
        .children(rows)
}

/// One setting: label on the left, its control on the right.
pub fn row(label: String, control: impl IntoElement, cx: &App) -> gpui_kit::AnyElement {
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_4()
        .p_4()
        .max_w(gpui_kit::px(560.))
        .rounded_lg()
        .bg(cx.theme().background)
        .border_1()
        .border_color(cx.theme().border)
        .child(label)
        .child(control)
        .into_any_element()
}

use gpui_kit::component::{ActiveTheme as _, Sizable as _, spinner::Spinner};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{App, IntoElement, ParentElement as _, Styled as _, div};

/// Footer line with an optional spinner.
pub fn status_bar(busy: bool, text: String, cx: &App) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_4()
        .py_2()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .when(busy, |d| d.child(Spinner::new().xsmall()))
        .child(text)
}

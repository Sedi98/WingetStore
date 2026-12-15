use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, checkbox::Checkbox, spinner::Spinner, tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::model::Entry;

/// One checkbox row with a tooltip (description + id) and a spinner while busy.
pub fn app_row(
    entry: &Entry,
    checked: bool,
    busy: bool,
    on_change: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let id = &entry.id;
    let tip = SharedString::from(if entry.description.is_empty() {
        id.clone()
    } else {
        format!("{}\n{id}", entry.description)
    });
    div()
        .id(SharedString::from(format!("row-{id}")))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .flex()
        .items_center()
        .gap_2()
        .child(
            Checkbox::new(SharedString::from(format!("chk-{id}")))
                .label(entry.name.clone())
                .checked(checked)
                .on_change(on_change),
        )
        .when(busy, |d| d.child(Spinner::new().small()))
        .into_any_element()
}

/// Bordered card with an accent bar, a bold title and the given rows.
pub fn card(title: String, accent: Hsla, rows: Vec<AnyElement>, cx: &App) -> AnyElement {
    let theme = cx.theme();
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .bg(theme.background)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .mb_1()
                .child(div().w(px(4.)).h(px(18.)).rounded_sm().bg(accent))
                .child(div().font_weight(gpui_kit::FontWeight::BOLD).child(title)),
        )
        .children(rows)
        .into_any_element()
}

/// Masonry-ish layout: cards alternate between two equal columns.
pub fn two_columns(cards: Vec<AnyElement>) -> impl IntoElement {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (i, c) in cards.into_iter().enumerate() {
        if i % 2 == 0 {
            left.push(c)
        } else {
            right.push(c)
        }
    }
    let column = |items: Vec<AnyElement>| div().flex().flex_col().flex_1().gap_4().children(items);
    div()
        .flex()
        .gap_4()
        .items_start()
        .child(column(left))
        .child(column(right))
}

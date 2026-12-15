use std::rc::Rc;

use gpui_kit::component::{ActiveTheme as _, WindowExt as _};
use gpui_kit::{
    App, InteractiveElement as _, ParentElement as _, StatefulInteractiveElement as _, Styled as _,
    Window, div, px,
};

use crate::i18n::I18n;
use crate::model::{Op, QueueItem};

/// Ask the user to confirm the queued changes; `on_apply` runs with the items when they accept.
pub fn open(
    window: &mut Window,
    cx: &mut App,
    t: I18n,
    items: Vec<QueueItem>,
    on_apply: impl Fn(Vec<QueueItem>, &mut Window, &mut App) + 'static,
) {
    let on_apply = Rc::new(on_apply);
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let theme = cx.theme();
        let (muted, ok, bad) = (theme.muted_foreground, theme.success, theme.danger);
        let list = div()
            .id("confirm-list")
            .flex()
            .flex_col()
            .gap_1()
            .max_h(px(280.))
            .overflow_y_scroll()
            .children(items.iter().map(|item| {
                let label = match item.op {
                    Op::Installing => div().text_color(ok).child(t.t("confirm.install")),
                    Op::Removing => div().text_color(bad).child(t.t("confirm.remove")),
                };
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_sm()
                    .child(label)
                    .child(item.name.clone())
                    .child(div().text_color(muted).child(item.id.clone()))
            }));
        let (items, on_apply) = (items.clone(), on_apply.clone());
        alert
            .title(t.tf("confirm.title", &[("n", &items.len().to_string())]))
            .description(t.t("confirm.description"))
            .child(list)
            .confirm()
            .ok_text(t.t("confirm.apply"))
            .on_ok(move |_, window, cx| {
                on_apply(items.clone(), window, cx);
                true
            })
    });
}

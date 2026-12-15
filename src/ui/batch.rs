use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, WindowExt as _,
    button::{Button, ButtonVariants as _},
    progress::Progress,
    spinner::Spinner,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, Context, Entity, IntoElement, ParentElement as _, Render, Styled as _, Window, div,
};

use crate::i18n::I18n;
use crate::model::{Op, QueueItem, Step};

/// Live state of one install/uninstall batch; rendered inside the progress dialog.
pub struct Batch {
    items: Vec<(QueueItem, Step)>,
    finished: bool,
    i18n: I18n,
}

impl Batch {
    pub fn new(items: &[QueueItem], i18n: I18n) -> Self {
        Self {
            items: items.iter().map(|i| (i.clone(), Step::Pending)).collect(),
            finished: false,
            i18n,
        }
    }

    pub fn set_step(&mut self, idx: usize, step: Step, cx: &mut Context<Self>) {
        self.items[idx].1 = step;
        cx.notify();
    }

    pub fn finish(&mut self, cx: &mut Context<Self>) {
        self.finished = true;
        cx.notify();
    }

    /// Show `batch` in a non-dismissable dialog (its own Close button appears when finished).
    pub fn open_dialog(batch: Entity<Self>, title: String, window: &mut Window, cx: &mut App) {
        window.defer(cx, move |window, cx| {
            window.open_dialog(cx, move |dialog, _, _| {
                dialog
                    .title(title.clone())
                    .child(batch.clone())
                    .close_button(false)
                    .overlay_closable(false)
                    .keyboard(false)
            });
        });
    }
}

impl Render for Batch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (muted, ok, bad) = (theme.muted_foreground, theme.success, theme.danger);
        let t = &self.i18n;
        let total = self.items.len();
        let done = self.items.iter().filter(|(_, s)| s.is_finished()).count();
        let failed = self
            .items
            .iter()
            .filter(|(_, s)| matches!(s, Step::Failed(_)))
            .count();
        let summary = if self.finished {
            t.tf(
                "batch.finished",
                &[
                    ("ok", &(done - failed).to_string()),
                    ("failed", &failed.to_string()),
                ],
            )
        } else {
            t.tf(
                "batch.progress",
                &[("done", &done.to_string()), ("total", &total.to_string())],
            )
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Progress::new("batch-progress").value(done as f32 / total.max(1) as f32 * 100.))
            .child(div().text_sm().text_color(muted).child(summary))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(self.items.iter().map(|(item, step)| {
                        let status = match step {
                            Step::Pending => div().text_color(muted).child(t.t("batch.waiting")),
                            Step::Running => div().child(Spinner::new().xsmall()),
                            Step::Done => {
                                div()
                                    .text_color(ok)
                                    .child(t.t(if item.op == Op::Installing {
                                        "batch.installed"
                                    } else {
                                        "batch.removed"
                                    }))
                            }
                            Step::Failed(e) => div()
                                .text_color(bad)
                                .child(t.tf("batch.failed", &[("error", e)])),
                        };
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .text_sm()
                            .child(item.name.clone())
                            .child(status)
                    })),
            )
            .when(self.finished, |d| {
                d.child(
                    div().flex().justify_end().child(
                        Button::new("batch-close")
                            .primary()
                            .label(t.t("batch.close"))
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
            })
    }
}

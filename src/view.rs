//! Rendering of the main window.
use gpui_kit::component::{
    ActiveTheme as _, IconName,
    button::{Button, ButtonGroup, ButtonVariants as _},
    input::Input,
    select::Select,
    sidebar::{Sidebar, SidebarCollapsible, SidebarMenu, SidebarMenuItem},
};
use gpui_kit::component::{Disableable as _, Selectable as _};
use gpui_kit::{
    AnyElement, Context, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};

use crate::model::{Entry, Status};
use crate::settings::ThemePref;
use crate::store::{Page, Store};
use crate::ui::{card, settings_page, status_bar::status_bar};

/// A card to draw: title, accent colour and its apps.
struct CardSpec {
    title: String,
    accent: Hsla,
    entries: Vec<Entry>,
}

impl Store {
    fn status_text(&self) -> String {
        let t = &self.i18n;
        match &self.status {
            Status::Checking => t.t("status.checking"),
            Status::Ready => t.t("status.ready"),
            Status::Done => t.t("status.done"),
            Status::Applying(n) => t.tf("status.applying", &[("n", &n.to_string())]),
            Status::InvalidCatalog(e) => t.tf("status.invalid_catalog", &[("error", e)]),
            Status::Error(e) => e.clone(),
        }
    }

    /// Search-results card (when searching) or one card per catalog category.
    fn card_specs(&self, query: &str, cx: &gpui_kit::App) -> Vec<CardSpec> {
        let t = &self.i18n;
        let theme = cx.theme();
        let accents = [
            theme.primary,
            theme.info,
            theme.success,
            theme.warning,
            theme.danger,
            theme.accent_foreground,
        ];
        if self.searching || !query.is_empty() {
            let title = if self.searching {
                t.t("search.searching")
            } else {
                t.tf("search.results", &[("n", &self.results.len().to_string())])
            };
            return vec![CardSpec {
                title,
                accent: theme.primary,
                entries: self.results.clone(),
            }];
        }
        self.categories
            .iter()
            .enumerate()
            .map(|(i, c)| CardSpec {
                title: t.t_or(&format!("cat.{}", c.title), &c.title),
                accent: accents[i % accents.len()],
                entries: c
                    .apps
                    .iter()
                    .map(|a| Entry {
                        name: a.name.clone(),
                        id: a.id.clone(),
                        description: t.t_or(&format!("desc.{}", a.id), &a.description),
                    })
                    .collect(),
            })
            .collect()
    }

    fn entry_row(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let id = entry.id.clone();
        card::app_row(
            entry,
            self.selection.is_checked(&entry.id),
            self.selection.busy_op(&entry.id).is_some(),
            cx.listener(move |this, value: &bool, _, cx| this.toggle(&id, *value, cx)),
        )
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let queued = self.selection.queued_count();
        div()
            .flex()
            .items_center()
            .gap_3()
            .p_4()
            .child(
                div()
                    .flex_1()
                    .child(Input::new(&self.query).cleanable(true)),
            )
            .child(
                Button::new("apply")
                    .primary()
                    .icon(IconName::Check)
                    .label(self.i18n.tf("apply.button", &[("n", &queued.to_string())]))
                    .disabled(queued == 0)
                    .on_click(cx.listener(|this, _, window, cx| this.apply_queue(window, cx))),
            )
    }
}

impl Store {
    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let item = |page: Page, icon: IconName, key: &str| {
            let label = self.i18n.t(key);
            SidebarMenuItem::new(label.clone())
                .id(key.to_string())
                .icon(icon)
                .accessibility_label(label)
                .active(self.page == page)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }))
        };
        Sidebar::new("nav")
            .collapsible(SidebarCollapsible::Icon)
            .collapsed(true)
            .child(
                SidebarMenu::new()
                    .child(item(Page::Apps, IconName::LayoutDashboard, "nav.apps"))
                    .child(item(Page::Settings, IconName::Settings, "nav.settings")),
            )
    }

    fn settings_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let t = &self.i18n;
        let theme_group = ButtonGroup::new("theme-pref")
            .outline()
            .compact()
            .children(ThemePref::ALL.into_iter().map(|p| {
                Button::new(SharedString::from(format!("theme-{}", p.code())))
                    .label(t.t(&format!("theme.{}", p.code())))
                    .selected(self.theme == p)
            }))
            .on_click(cx.listener(|this, clicks: &Vec<usize>, window, cx| {
                if let Some(&pref) = clicks.first().and_then(|&i| ThemePref::ALL.get(i)) {
                    this.set_theme(pref, window, cx);
                }
            }));
        settings_page::page(
            t.t("settings.title"),
            t.t("settings.subtitle"),
            vec![
                settings_page::section(
                    t.t("settings.section.general"),
                    vec![settings_page::row(
                        t.t("settings.language"),
                        t.t("settings.language.desc"),
                        Select::new(&self.lang_select).w(px(180.)),
                        cx,
                    )],
                    cx,
                ),
                settings_page::section(
                    t.t("settings.section.appearance"),
                    vec![settings_page::row(
                        t.t("settings.theme"),
                        t.t("settings.theme.desc"),
                        theme_group,
                        cx,
                    )],
                    cx,
                ),
            ],
            cx,
        )
    }

    fn apps_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let query = self.query_text(cx);
        let cards: Vec<AnyElement> = self
            .card_specs(&query, cx)
            .into_iter()
            .map(|spec| {
                let rows = spec.entries.iter().map(|e| self.entry_row(e, cx)).collect();
                card::card(spec.title, spec.accent, rows, cx)
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(self.header(cx))
            .child(
                div()
                    .id("cards")
                    .flex_1()
                    .overflow_y_scroll()
                    .px_4()
                    .pb_4()
                    .child(card::two_columns(cards)),
            )
            .into_any_element()
    }
}

impl Render for Store {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let (fg, panel) = (theme.foreground, theme.muted);
        let busy = self.loading_installed || self.selection.any_busy();
        let body = match self.page {
            Page::Apps => self.apps_view(cx),
            Page::Settings => self.settings_view(cx).into_any_element(),
        };

        div()
            .flex()
            .size_full()
            .bg(panel)
            .text_color(fg)
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(div().flex_1().min_h_0().child(body))
                    .child(status_bar(busy, self.status_text(), cx)),
            )
    }
}

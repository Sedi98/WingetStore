//! Application state and the operations that change it (rendering lives in `view.rs`).
use std::collections::HashMap;
use std::time::Duration;

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::select::SelectEvent;
use gpui_kit::{AppContext as _, Context, Entity, Subscription, Task, Window};

use crate::catalog;
use crate::i18n::I18n;
use crate::model::{Entry, QueueItem, Status, Step};
use crate::selection::Selection;
use crate::settings::ThemePref;
use crate::ui::choice_select::{self, Choice, ChoiceSelect};
use crate::ui::{batch::Batch, confirm};
use crate::winget;

const MIN_QUERY_CHARS: usize = 2;
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(400);

/// Which page the sidebar shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Apps,
    Settings,
}

fn theme_choices(i18n: &I18n) -> Vec<Choice> {
    ThemePref::ALL
        .into_iter()
        .map(|p| Choice::new(p.code(), i18n.t(&format!("theme.{}", p.code()))))
        .collect()
}

pub struct Store {
    pub query: Entity<InputState>,
    pub lang_select: Entity<ChoiceSelect>,
    pub theme_select: Entity<ChoiceSelect>,
    pub theme: ThemePref,
    pub page: Page,
    pub selection: Selection,
    pub results: Vec<Entry>,
    pub categories: Vec<catalog::Category>,
    pub searching: bool,
    pub loading_installed: bool,
    pub status: Status,
    pub i18n: I18n,
    generation: u64,
    _search_task: Task<()>,
    _subscriptions: Vec<Subscription>,
}

impl Store {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let i18n = I18n::load();
        let query =
            cx.new(|cx| InputState::new(window, cx).placeholder(i18n.t("search.placeholder")));
        let sub = cx.subscribe_in(&query, window, |this, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.schedule_search(cx);
            }
        });
        let lang_select = choice_select::state(
            i18n.langs()
                .iter()
                .map(|l| Choice::new(l.code.clone(), l.name.clone()))
                .collect(),
            i18n.current_code(),
            window,
            cx,
        );
        let lang_sub = cx.subscribe_in(&lang_select, window, |this, _, event, window, cx| {
            if let SelectEvent::Confirm(Some(code)) = event {
                this.set_language(code, window, cx);
            }
        });
        let theme = ThemePref::load();
        theme.apply(window, cx);
        let theme_select = choice_select::state(theme_choices(&i18n), theme.code(), window, cx);
        let theme_sub = cx.subscribe_in(&theme_select, window, |this, _, event, window, cx| {
            if let SelectEvent::Confirm(Some(code)) = event
                && let Some(pref) = ThemePref::from_code(code)
            {
                this.set_theme(pref, window, cx);
            }
        });
        let (categories, warning) = catalog::load();
        let mut this = Self {
            categories,
            query,
            lang_select,
            theme_select,
            theme,
            page: Page::Apps,
            selection: Selection::default(),
            results: Vec::new(),
            searching: false,
            loading_installed: true,
            status: Status::Checking,
            i18n,
            generation: 0,
            _search_task: Task::ready(()),
            _subscriptions: vec![sub, lang_sub, theme_sub],
        };
        this.refresh_installed(cx);
        if let Some(w) = warning {
            this.status = Status::InvalidCatalog(w);
        }
        this
    }

    /// Current search text, trimmed.
    pub fn query_text(&self, cx: &gpui_kit::App) -> String {
        self.query.read(cx).value().trim().to_string()
    }

    /// Re-read the installed set from winget on every launch and after every operation.
    fn refresh_installed(&mut self, cx: &mut Context<Self>) {
        self.loading_installed = true;
        cx.spawn(async move |this, cx| {
            let result = cx.background_spawn(async { winget::installed() }).await;
            this.update(cx, |this, cx| {
                this.loading_installed = false;
                match result {
                    Ok(set) => {
                        this.selection.set_installed(set);
                        this.status = Status::Ready;
                    }
                    Err(e) => this.status = Status::Error(e),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn schedule_search(&mut self, cx: &mut Context<Self>) {
        self.generation += 1;
        let generation = self.generation;
        let text = self.query_text(cx);
        if text.chars().count() < MIN_QUERY_CHARS {
            self.results.clear();
            self.searching = false;
            self._search_task = Task::ready(());
            cx.notify();
            return;
        }
        self.searching = true;
        self._search_task = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEARCH_DEBOUNCE).await;
            let result = cx
                .background_spawn(async move { winget::search(&text) })
                .await;
            this.update(cx, |this, cx| {
                if this.generation != generation {
                    return;
                }
                this.searching = false;
                match result {
                    Ok(pkgs) => {
                        this.results = pkgs
                            .into_iter()
                            .map(|p| Entry {
                                description: format!("{} · {}", p.id, p.version),
                                name: p.name,
                                id: p.id,
                            })
                            .collect()
                    }
                    Err(e) => this.status = Status::Error(e),
                }
                cx.notify();
            })
            .ok();
        });
        cx.notify();
    }

    /// Checkbox handler; ignored while winget is busy.
    pub fn toggle(&mut self, id: &str, checked: bool, cx: &mut Context<Self>) {
        if self.loading_installed {
            return;
        }
        self.selection.set_checked(id, checked);
        cx.notify();
    }

    pub fn set_language(&mut self, code: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.i18n.select(code);
        let placeholder = self.i18n.t("search.placeholder");
        self.query
            .update(cx, |q, cx| q.set_placeholder(placeholder, window, cx));
        choice_select::relabel(
            &self.theme_select,
            theme_choices(&self.i18n),
            self.theme.code(),
            window,
            cx,
        );
        cx.notify();
    }

    pub fn set_theme(&mut self, pref: ThemePref, window: &mut Window, cx: &mut Context<Self>) {
        self.theme = pref;
        pref.save();
        pref.apply(window, cx);
        cx.notify();
    }

    /// Step 1: list the queued changes (removals, then installs) and ask for confirmation.
    pub fn apply_queue(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let known: HashMap<&str, &str> = self
            .categories
            .iter()
            .flat_map(|c| c.apps.iter().map(|a| (a.id.as_str(), a.name.as_str())))
            .chain(
                self.results
                    .iter()
                    .map(|r| (r.id.as_str(), r.name.as_str())),
            )
            .collect();
        let items: Vec<QueueItem> = self
            .selection
            .pending()
            .into_iter()
            .map(|(id, op)| QueueItem {
                name: known
                    .get(id.as_str())
                    .map_or_else(|| id.clone(), |n| n.to_string()),
                id,
                op,
            })
            .collect();
        if items.is_empty() {
            return;
        }
        let view = cx.entity();
        confirm::open(
            window,
            cx,
            self.i18n.clone(),
            items,
            move |items, window, cx| {
                view.update(cx, |this, cx| this.start_batch(items, window, cx));
            },
        );
    }

    /// Step 2: run the changes one after another while a progress dialog is shown.
    fn start_batch(&mut self, items: Vec<QueueItem>, window: &mut Window, cx: &mut Context<Self>) {
        let batch = cx.new(|_| Batch::new(&items, self.i18n.clone()));
        for item in &items {
            self.selection.start(&item.id, item.op);
        }
        self.status = Status::Applying(items.len());
        cx.notify();
        Batch::open_dialog(batch.clone(), self.i18n.t("batch.title"), window, cx);

        cx.spawn(async move |this, cx| {
            for (idx, item) in items.into_iter().enumerate() {
                batch.update(cx, |b, cx| b.set_step(idx, Step::Running, cx));
                let QueueItem { id, op, .. } = item;
                let task_id = id.clone();
                let result = cx
                    .background_spawn(async move { op.execute(&task_id) })
                    .await;
                let step = result.map_or_else(Step::Failed, |()| Step::Done);
                batch.update(cx, |b, cx| b.set_step(idx, step, cx));
                this.update(cx, |this, cx| {
                    this.selection.finish(&id);
                    cx.notify();
                })
                .ok();
            }
            batch.update(cx, |b, cx| b.finish(cx));
            this.update(cx, |this, cx| {
                this.status = Status::Done;
                this.refresh_installed(cx);
            })
            .ok();
        })
        .detach();
    }
}

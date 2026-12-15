use gpui_kit::component::{
    IndexPath,
    select::{SearchableVec, SelectItem, SelectState},
};
use gpui_kit::{AppContext as _, Context, Entity, SharedString, Window};

/// One option of a dropdown: `value` identifies it, `label` is shown.
#[derive(Clone)]
pub struct Choice {
    pub value: SharedString,
    pub label: SharedString,
}

impl Choice {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

impl SelectItem for Choice {
    type Value = SharedString;

    fn title(&self) -> SharedString {
        self.label.clone()
    }

    fn value(&self) -> &SharedString {
        &self.value
    }
}

pub type ChoiceSelect = SelectState<SearchableVec<Choice>>;

/// Dropdown state listing `choices` with the one whose value is `current` preselected.
pub fn state<T: 'static>(
    choices: Vec<Choice>,
    current: &str,
    window: &mut Window,
    cx: &mut Context<T>,
) -> Entity<ChoiceSelect> {
    let selected = choices
        .iter()
        .position(|c| c.value == current)
        .map(IndexPath::new);
    cx.new(|cx| SelectState::new(SearchableVec::new(choices), selected, window, cx))
}

/// Replace the options (e.g. after a language change) keeping `current` selected.
pub fn relabel<T: 'static>(
    select: &Entity<ChoiceSelect>,
    choices: Vec<Choice>,
    current: &str,
    window: &mut Window,
    cx: &mut Context<T>,
) {
    let current: SharedString = current.to_string().into();
    select.update(cx, |s, cx| {
        s.set_items(SearchableVec::new(choices), window, cx);
        s.set_selected_value(&current, window, cx);
    });
}

//! Which apps are installed, ticked for install, unticked for removal, or currently being processed.
use std::collections::{HashMap, HashSet};

use crate::model::Op;

#[derive(Default)]
pub struct Selection {
    installed: HashSet<String>,
    marked: HashSet<String>,   // not installed, checked => install
    unmarked: HashSet<String>, // installed, unchecked => remove
    busy: HashMap<String, Op>,
}

impl Selection {
    pub fn set_installed(&mut self, installed: HashSet<String>) {
        self.installed = installed;
    }

    pub fn busy_op(&self, id: &str) -> Option<Op> {
        self.busy.get(id).copied()
    }

    pub fn any_busy(&self) -> bool {
        !self.busy.is_empty()
    }

    /// Checkbox state: in-flight operations win, otherwise installed-unless-unticked or ticked.
    pub fn is_checked(&self, id: &str) -> bool {
        match self.busy_op(id) {
            Some(op) => op == Op::Installing,
            None => {
                (self.installed.contains(id) && !self.unmarked.contains(id))
                    || self.marked.contains(id)
            }
        }
    }

    /// Record a checkbox change; ignored while the app is being processed.
    pub fn set_checked(&mut self, id: &str, checked: bool) {
        if self.busy.contains_key(id) {
            return;
        }
        let (set, add) = if self.installed.contains(id) {
            (&mut self.unmarked, !checked)
        } else {
            (&mut self.marked, checked)
        };
        if add {
            set.insert(id.to_string());
        } else {
            set.remove(id);
        }
    }

    pub fn queued_count(&self) -> usize {
        self.marked.len() + self.unmarked.len()
    }

    /// Queued changes, removals first, each group sorted by id.
    pub fn pending(&self) -> Vec<(String, Op)> {
        [
            (&self.unmarked, Op::Removing),
            (&self.marked, Op::Installing),
        ]
        .into_iter()
        .flat_map(|(set, op)| {
            let mut ids: Vec<&String> = set.iter().collect();
            ids.sort();
            ids.into_iter().map(move |id| (id.clone(), op))
        })
        .collect()
    }

    pub fn start(&mut self, id: &str, op: Op) {
        self.marked.remove(id);
        self.unmarked.remove(id);
        self.busy.insert(id.to_string(), op);
    }

    pub fn finish(&mut self, id: &str) {
        self.busy.remove(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_installed(ids: &[&str]) -> Selection {
        let mut s = Selection::default();
        s.set_installed(ids.iter().map(|s| s.to_string()).collect());
        s
    }

    #[test]
    fn ticking_and_unticking() {
        let mut s = with_installed(&["a"]);
        assert!(s.is_checked("a") && !s.is_checked("b"));
        s.set_checked("a", false);
        s.set_checked("b", true);
        assert!(!s.is_checked("a") && s.is_checked("b"));
        assert_eq!(
            s.pending(),
            vec![("a".into(), Op::Removing), ("b".into(), Op::Installing)]
        );
        s.set_checked("a", true);
        s.set_checked("b", false);
        assert_eq!(s.queued_count(), 0);
    }

    #[test]
    fn busy_overrides_and_blocks_changes() {
        let mut s = with_installed(&["a"]);
        s.set_checked("a", false);
        s.start("a", Op::Removing);
        assert_eq!(s.queued_count(), 0);
        assert!(!s.is_checked("a") && s.any_busy());
        s.set_checked("a", true);
        assert!(!s.is_checked("a"));
        s.finish("a");
        assert!(!s.any_busy());
    }
}

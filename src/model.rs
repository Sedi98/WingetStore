//! Plain data types shared by the store and the UI.
use crate::winget;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Installing,
    Removing,
}

impl Op {
    pub fn execute(self, id: &str) -> Result<(), String> {
        match self {
            Op::Installing => winget::install(id),
            Op::Removing => winget::uninstall(id),
        }
    }
}

#[derive(Clone, PartialEq)]
pub enum Step {
    Pending,
    Running,
    Done,
    Failed(String),
}

impl Step {
    pub fn is_finished(&self) -> bool {
        matches!(self, Step::Done | Step::Failed(_))
    }
}

/// Language-independent status line; translated when rendered so a language switch updates it.
#[derive(Clone)]
pub enum Status {
    Checking,
    Ready,
    Applying(usize),
    Done,
    InvalidCatalog(String),
    Error(String),
}

/// One app shown in a card (catalog entry or search hit).
#[derive(Clone)]
pub struct Entry {
    pub name: String,
    pub id: String,
    pub description: String,
}

/// One queued change awaiting confirmation / execution.
#[derive(Clone)]
pub struct QueueItem {
    pub name: String,
    pub id: String,
    pub op: Op,
}

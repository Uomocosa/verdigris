use crate::rules::{PendingEntering, PendingReplacement};

pub struct ReplacementState<E> {
    pub pending: Vec<PendingReplacement<E>>,
    pub entering: Vec<PendingEntering<E>>,
}

impl<E> Default for ReplacementState<E> {
    fn default() -> Self {
        Self {
            pending: Vec::new(),
            entering: Vec::new(),
        }
    }
}

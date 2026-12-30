use crate::rules::{self, PendingEntering, PendingReplacement};
use std::collections::VecDeque;

pub struct ReplacementState<E> {
    pub pending: Vec<PendingReplacement<E>>,
    pub entering: Vec<PendingEntering<E>>,
    pub delayed: VecDeque<(E, Vec<rules::ReplacementInstance>)>,
    pub sequence: bool,
    pub commander_offers: Vec<(
        rules::ReplacementInstance,
        Vec<Option<magic_vocabulary::logic::ArgValue>>,
    )>,
}

impl<E> Default for ReplacementState<E> {
    fn default() -> Self {
        Self {
            pending: Vec::new(),
            entering: Vec::new(),
            delayed: VecDeque::new(),
            sequence: false,
            commander_offers: Vec::new(),
        }
    }
}

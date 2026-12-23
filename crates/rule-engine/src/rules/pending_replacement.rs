use crate::actions;
use crate::rules;

pub struct PendingReplacement<E> {
    pub choice: Option<actions::Choice>,
    pub event: Option<E>,
    pub options: Vec<(rules::ReplacementInstance, rules::ReplacementOutcome)>,
    pub applied: Vec<rules::ReplacementInstance>,
    pub remaining: Vec<E>,
}

impl<E> Default for PendingReplacement<E> {
    fn default() -> Self {
        Self {
            choice: None,
            event: None,
            options: Vec::new(),
            applied: Vec::new(),
            remaining: Vec::new(),
        }
    }
}

#[rustfmt::skip]
impl<E> PendingReplacement<E> {
    pub fn take_applied(&mut self) -> Vec<rules::ReplacementInstance> { std::mem::take(&mut self.applied) }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;

    use super::PendingReplacement;

    #[test]
    fn test_usage() {
        let mut pending = PendingReplacement::<events::Draw>::default();
        assert_eq!(pending.choice, None);
        assert_eq!(pending.event, None);
        assert_eq!(pending.options, Vec::new());
        assert_eq!(pending.applied, Vec::new());
        assert_eq!(pending.remaining, Vec::new());
        pending.applied.push(rules::ReplacementInstance {
            source: bevy::prelude::Entity::PLACEHOLDER,
            change: rules::RuleChange {
                target: rules::Target::event::<events::Draw>(),
                change: rules::Change::Must,
            },
            pair: None,
        });
        assert_eq!(pending.take_applied().len(), 1);
        assert_eq!(pending.applied, Vec::new());
    }
}

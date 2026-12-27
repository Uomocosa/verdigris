use crate::logic;
use crate::terms;

/// 614.1.
///
/// Some continuous effects are replacement effects. Like prevention effects (see rule 615),
/// replacement effects apply continuously as events happen—they aren’t locked in ahead of time.
/// Such effects watch for a particular event that would happen and completely or partially replace
/// that event with a different event. They act like “shields” around whatever they’re affecting.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Replacement {
    Rule(Box<terms::RuleChange>),
}

impl Replacement {
    /// 614.12a: the entering modification also does `effect` on the new object (400.7j), after
    /// the move; `devoured(..)` is the use.
    #[must_use]
    pub fn with_follow_up(self, effect: logic::Effect) -> Self {
        let Self::Rule(mut change) = self;
        if let terms::Change::Modify { modification, .. } = &mut change.change {
            *modification = terms::EnteringModification::WithFollowUp {
                modification: Box::new(modification.clone()),
                effect: Box::new(effect),
            };
        }
        Self::Rule(change)
    }

    #[must_use]
    pub fn if_(self, condition: impl Into<logic::Condition>) -> Self {
        let Self::Rule(mut change) = self;
        match &mut change.change {
            terms::Change::Modify { when, .. } | terms::Change::Instead { when, .. } => {
                *when = when.clone() & condition.into();
            }
            _ => {}
        }
        Self::Rule(change)
    }
}

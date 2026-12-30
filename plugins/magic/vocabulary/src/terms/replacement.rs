use crate::logic;
use crate::terms;

/// 614.1.
///
/// Some continuous effects are replacement effects. Like prevention effects (see rule 615),
/// replacement effects apply continuously as events happen—they aren’t locked in ahead of time.
/// Such effects watch for a particular event that would happen and completely or partially replace
/// that event with a different event. They act like “shields” around whatever they’re affecting.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Replacement {
    Rule(Box<terms::RuleChange>),
}

impl Replacement {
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

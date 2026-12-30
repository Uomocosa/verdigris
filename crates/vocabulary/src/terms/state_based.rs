use crate::logic;
use crate::terms;

/// A static ability performed as a state-based action any time its condition holds
/// (702.179a).
///
/// It is not a triggered ability and not an any-time ability: the state-based pass
/// (704.3) checks the condition with the permanent as the ability's source, so "you"
/// is its controller, and performs the effect then, simultaneously with the other
/// state-based actions. 702.179a: "This is a state-based action."
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct StateBased {
    pub when: logic::Condition,
    pub then: logic::Effect,
    /// The keyword that wrote this ability, stamped by `stamp_instance`; the cause
    /// the performed effect announces. Empty until stamped.
    pub cause: terms::EventId,
}

impl StateBased {
    /// A state-based action ability: whenever `when` holds for the permanent's
    /// controller, `then` is performed in the state-based pass.
    #[must_use]
    pub const fn new(when: logic::Condition, then: logic::Effect) -> Self {
        Self {
            when,
            then,
            cause: terms::EventId(""),
        }
    }

    /// Stamps the instance of keyword `id` onto this ability's condition and effect.
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        if self.cause.is_empty() {
            self.cause = terms::EventId(*id);
        }
        self.when.stamp_paid_instance(id, instance);
        self.then.stamp_paid_instance(id, instance);
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::StateBased;

    #[test]
    fn test_usage() {
        let ability = StateBased::new(
            logic::Condition::True,
            logic::Effect::from_kind(terms::EffectKind::Nothing),
        );
        assert_eq!(ability.when, logic::Condition::True);
        assert_eq!(ability.then.kind, terms::EffectKind::Nothing);
        assert_eq!(ability.cause, terms::EventId(""));
    }
}

use crate::logic;
use crate::terms;

/// A static ability performed any time its condition holds (702.131b).
///
/// It is not a triggered ability and not a state-based action: the engine rule that owns
/// the settle slot checks the condition, with the permanent as the ability’s source, and
/// performs the effect then. 702.131b: “Any time you control ten or more permanents and you
/// don’t have the city’s blessing, you get the city’s blessing for the rest of the game.”
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct AnyTime {
    pub when: logic::Condition,
    pub then: logic::Effect,
    /// The keyword that wrote this ability, stamped by `stamp_instance`; the cause
    /// the performed effect announces. Empty until stamped.
    pub cause: terms::EventId,
}

impl AnyTime {
    /// An any-time ability: whenever `when` holds for the permanent’s controller, `then`
    /// happens.
    #[must_use]
    pub const fn new(when: logic::Condition, then: logic::Effect) -> Self {
        Self {
            when,
            then,
            cause: terms::EventId(""),
        }
    }

    /// Stamps the instance of keyword `id` onto this ability’s condition and effect
    /// (702.157b).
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

    use super::AnyTime;

    #[test]
    fn test_usage() {
        let ability = AnyTime::new(
            logic::Condition::True,
            logic::Effect::from_kind(terms::EffectKind::Nothing),
        );
        assert_eq!(ability.when, logic::Condition::True);
        assert_eq!(ability.then.kind, terms::EffectKind::Nothing);
    }
}

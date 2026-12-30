use crate::logic;
use crate::terms;

/// A static ability performed as a turn-based action at a named moment (702.26a, 703.4a).
///
/// It is not a triggered ability: nothing is put on the stack (502.1: "This turn-based action
/// doesn't use the stack"). The engine rule that owns the moment reads it from the permanent's
/// characteristics and performs the effect then, with the permanent as the ability's source, so
/// "you" is its controller. 702.26a: "During each player's untap step, before the active player
/// untaps permanents, all phased-in permanents with phasing that player controls "phase out.""
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TurnBased {
    pub moment: terms::TriggerEvent,
    pub then: logic::Effect,
    /// The keyword that wrote this ability, stamped by `stamp_instance`; the cause
    /// the performed effect announces. Empty until stamped.
    pub cause: terms::EventId,
}

impl TurnBased {
    /// A turn-based action ability: at `moment` for the permanent's controller, `then` happens.
    #[must_use]
    pub const fn new(moment: terms::TriggerEvent, then: logic::Effect) -> Self {
        Self {
            moment,
            then,
            cause: terms::EventId(""),
        }
    }

    /// Stamps the instance of keyword `id` onto this ability's effect (702.157b).
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        if self.cause.is_empty() {
            self.cause = terms::EventId(*id);
        }
        self.then.stamp_paid_instance(id, instance);
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::TurnBased;

    #[test]
    fn test_usage() {
        let ability = TurnBased::new(
            terms::TriggerEvent::BeginningOfStep(logic::Step::Untap, logic::Players::You),
            logic::Effect::from_kind(terms::EffectKind::Nothing),
        );
        assert_eq!(
            ability.moment,
            terms::TriggerEvent::BeginningOfStep(logic::Step::Untap, logic::Players::You)
        );
        assert_eq!(ability.then.kind, terms::EffectKind::Nothing);
        assert_eq!(ability.cause, terms::EventId(""));
    }
}

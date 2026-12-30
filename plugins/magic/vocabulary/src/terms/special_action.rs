use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// 116.1.
///
/// Special actions are actions a player may take when they have priority that don’t use the
/// stack. These are not to be confused with turn-based actions and state-based actions,
/// which the game generates automatically. (See rule 703, “Turn-Based Actions,” and rule 704,
/// “State-Based Actions.”)
///
/// # Notes
///
/// A special action written in a keyword (116.2f suspend, 116.2g companion, 116.2h
/// foretell, 116.2k plot): “[Cost:] to [effect],” taken immediately, never put on the
/// stack. The one generic rule that runs a `special_action` pays `cost` and performs
/// `effect`; the generic legality reads the written `functions_in` and `only_if` and
/// maps a failure to the owning rule's restriction ids. Priority (116.1) is not
/// written here: each 116.2 rule's legality keeps it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct SpecialAction {
    /// The cost paid to exile the card (702.143a “pay {2}”).
    pub cost: logic::Cost,
    /// What taking the action does (“exile this card”).
    pub effect: logic::Effect,
    /// 113.6b: the zone this action is taken from.
    pub functions_in: Option<terms::ZoneName>,
    /// The timing the rule states (“during their turn”, 116.2h).
    pub only_if: Option<logic::Condition>,
}

impl SpecialAction {
    /// Stamps the instance of keyword `id` onto this action's paid-cost reads (702.157b).
    pub(crate) fn stamp_paid_instance(&mut self, id: terms::KeywordId, instance: u32) {
        self.effect.stamp_paid_instance(id, instance);
        if let Some(condition) = &mut self.only_if {
            condition.stamp_paid_instance(id, instance);
        }
    }
}

#[atomic_delegates]
impl SpecialAction {
    /// 113.6b: this action is taken only from `zone`.
    #[must_use]
    pub fn functions_in(self, zone: impl Into<terms::ZoneName>) -> Self {}

    /// “Only if …” / “any time … during …”: when the action may be taken.
    #[must_use]
    pub fn only_if(self, condition: impl Into<logic::Condition>) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::THIS;
    use crate::card_text;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::SpecialAction;

    #[test]
    fn test_usage() {
        let action = SpecialAction {
            cost: cost![2].into(),
            effect: card_text::exile(THIS).into(),
            functions_in: None,
            only_if: None,
        }
        .functions_in(HAND)
        .only_if(logic::Condition::True);
        assert_eq!(action.functions_in, Some(terms::ZoneName::Hand));
        assert_eq!(action.only_if, Some(logic::Condition::True));
        assert_eq!(action.cost.mana, cost![2]);
    }
}

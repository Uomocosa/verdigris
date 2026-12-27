use crate::card_text;
use crate::logic;
use crate::terms;

pub fn bit_and_bitand_cost_or_effect(
    cost: logic::Cost,
    action: logic::CostOrEffect,
) -> terms::ActivationCost {
    let paid = card_text::pay(cost);
    let joined = paid & action;
    terms::ActivationCost::from(joined)
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text::{discard, exile, reveal, sacrifice, tap};
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::bit_and_bitand_cost_or_effect;

    #[test]
    fn test_usage() {
        let activation = bit_and_bitand_cost_or_effect(cost![W], exile(THIS));
        assert_eq!(activation.mana(), cost![W]);
        assert_eq!(activation.self_cost(), Some(terms::SelfCost::Exile));
        let tapped: terms::ActivationCost = tap(THIS).into();
        assert_eq!(tapped.permanent(), Some(terms::PermanentActivation::Tap));
        let discarded: terms::ActivationCost = discard(THIS).into();
        assert_eq!(discarded.self_cost(), Some(terms::SelfCost::Discard));
        let revealed: terms::ActivationCost = reveal(THIS).into();
        assert_eq!(revealed.self_cost(), Some(terms::SelfCost::Reveal));
        let sacrificed: terms::ActivationCost = sacrifice(THIS).into();
        assert_eq!(sacrificed.self_cost(), Some(terms::SelfCost::Sacrifice));
        let _ = logic::Cost::default();
    }
}

use crate::card_text;
use crate::logic;

pub fn bit_and_bitand_cost_or_effect(
    cost: logic::Mana,
    action: logic::CostOrEffect,
) -> logic::Cost {
    let paid = card_text::pay(cost);
    let joined = paid & action;
    logic::Cost::from(joined)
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
        assert_eq!(activation.mana, cost![W]);
        assert_eq!(activation.self_cost(), Some(terms::SelfCost::Exile));
        let tapped: logic::Cost = tap(THIS).into();
        assert_eq!(tapped.permanent(), Some(terms::PermanentActivation::Tap));
        let discarded: logic::Cost = discard(THIS).into();
        assert_eq!(discarded.self_cost(), Some(terms::SelfCost::Discard));
        let revealed: logic::Cost = reveal(THIS).into();
        assert_eq!(revealed.self_cost(), Some(terms::SelfCost::Reveal));
        let sacrificed: logic::Cost = sacrifice(THIS).into();
        assert_eq!(sacrificed.self_cost(), Some(terms::SelfCost::Sacrifice));
        let _ = logic::Mana::default();
    }
}

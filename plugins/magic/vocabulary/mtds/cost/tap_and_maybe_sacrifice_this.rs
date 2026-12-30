use crate::logic;
use crate::terms;
use terms::CostPart;
use terms::PermanentActivation;
use terms::SelfCost;

pub fn tap_and_maybe_sacrifice_this(cost: &logic::Cost) -> bool {
    if cost.mana != logic::Mana::default() {
        return false;
    }
    matches!(
        cost.parts.as_slice(),
        [CostPart::Permanent(PermanentActivation::Tap)]
            | [
                CostPart::Permanent(PermanentActivation::Tap),
                CostPart::SelfCost(SelfCost::Sacrifice)
            ]
            | [
                CostPart::SelfCost(SelfCost::Sacrifice),
                CostPart::Permanent(PermanentActivation::Tap)
            ]
    )
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text::sacrifice;
    use crate::card_text::tap;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::tap_and_maybe_sacrifice_this;

    #[test]
    fn test_usage() {
        let tapped: logic::Cost = tap(THIS).into();
        assert!(tap_and_maybe_sacrifice_this(&tapped));
        let tapped_and_sacrificed_this: logic::Cost = (tap(THIS) & sacrifice(THIS)).into();
        assert!(
            tap_and_maybe_sacrifice_this(&tapped_and_sacrificed_this),
            "a Treasure's cost: tap this and sacrifice this"
        );
        let with_mana = logic::Cost {
            mana: cost![1],
            parts: vec![terms::CostPart::Permanent(terms::PermanentActivation::Tap)],
        };
        assert!(
            !tap_and_maybe_sacrifice_this(&with_mana),
            "605.3a pays no mana part"
        );
        let sacrificed_this: logic::Cost = sacrifice(THIS).into();
        assert!(
            !tap_and_maybe_sacrifice_this(&sacrificed_this),
            "the tap is part of the cost this predicate accepts"
        );
        let untap = logic::Cost::from(terms::CostPart::Permanent(
            terms::PermanentActivation::Untap,
        ));
        assert!(!tap_and_maybe_sacrifice_this(&untap));
        assert!(!tap_and_maybe_sacrifice_this(&logic::Cost::default()));
    }
}

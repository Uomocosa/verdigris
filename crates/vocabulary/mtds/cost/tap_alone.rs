use crate::logic;
use crate::terms;

pub fn tap_alone(cost: &logic::Cost) -> bool {
    cost.mana == logic::Mana::default()
        && matches!(
            cost.parts.as_slice(),
            [terms::CostPart::Permanent(terms::PermanentActivation::Tap)]
        )
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text::tap;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::tap_alone;

    #[test]
    fn test_usage() {
        let tapped: logic::Cost = tap(THIS).into();
        assert!(tap_alone(&tapped));
        let with_mana = logic::Cost {
            mana: cost![1],
            parts: vec![terms::CostPart::Permanent(terms::PermanentActivation::Tap)],
        };
        assert!(!tap_alone(&with_mana), "605.3a pays no mana part");
        let untap = logic::Cost::from(terms::CostPart::Permanent(
            terms::PermanentActivation::Untap,
        ));
        assert!(!tap_alone(&untap));
        assert!(!tap_alone(&logic::Cost::default()));
    }
}

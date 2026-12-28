use crate::YOU;
use crate::card_text;
use crate::logic;
use crate::terms;

pub fn activation_parts_payable(cost: &logic::Cost) -> bool {
    let mut permanent: u32 = 0;
    let mut self_cost: u32 = 0;
    let mut tap_others: u32 = 0;
    let mut return_to_hand: u32 = 0;
    let mut materials: u32 = 0;
    for part in &cost.parts {
        match part {
            terms::CostPart::Permanent(_) => permanent = permanent.saturating_add(1),
            terms::CostPart::SelfCost(_) => self_cost = self_cost.saturating_add(1),
            terms::CostPart::TapOthers(_) => tap_others = tap_others.saturating_add(1),
            terms::CostPart::Tap {
                count: 1,
                minimum: 1,
                filter,
            } if *filter == card_text::another_creature()
                || *filter == card_text::another_creature() & card_text::controlled_by(YOU) =>
            {
                tap_others = tap_others.saturating_add(1);
            }
            terms::CostPart::ReturnToHand { count: 1, .. } => {
                return_to_hand = return_to_hand.saturating_add(1);
            }
            terms::CostPart::ExileMaterials(_) => {
                materials = materials.saturating_add(1);
            }
            _ => return false,
        }
    }
    permanent <= 1 && self_cost <= 1 && tap_others <= 1 && return_to_hand <= 1 && materials <= 1
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::YOU;
    use crate::card_text::{another_creature, controlled_by, one, sacrifice, tap};
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::activation_parts_payable;

    #[test]
    fn test_usage() {
        let tapped: logic::Cost = tap(THIS).into();
        assert!(activation_parts_payable(&tapped));
        let mana_only: logic::Cost = cost![2, R].into();
        assert!(activation_parts_payable(&mana_only));
        let station: logic::Cost = tap(one(another_creature())).into();
        assert!(activation_parts_payable(&station));
        let station_controlled: logic::Cost =
            tap(one(another_creature() & controlled_by(YOU))).into();
        assert!(activation_parts_payable(&station_controlled));
        let sacrificed: logic::Cost = sacrifice(one(another_creature())).into();
        assert!(!activation_parts_payable(&sacrificed));
        let twice = logic::Cost {
            mana: logic::Mana::default(),
            parts: vec![
                terms::CostPart::Permanent(terms::PermanentActivation::Tap),
                terms::CostPart::Permanent(terms::PermanentActivation::Tap),
            ],
        };
        assert!(!activation_parts_payable(&twice));
    }
}

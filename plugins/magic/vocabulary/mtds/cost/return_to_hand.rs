use crate::logic;
use crate::terms;

pub fn return_to_hand(cost: &logic::Cost) -> Option<logic::Filter> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::ReturnToHand { filter, .. } => Some(filter.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::return_to_hand;

    #[test]
    fn test_usage() {
        let filter = card_text::creature();
        let ninjutsu = logic::Cost {
            mana: logic::Mana::default(),
            parts: vec![terms::CostPart::ReturnToHand {
                count: 1,
                filter: filter.clone(),
            }],
        };
        assert_eq!(return_to_hand(&ninjutsu), Some(filter));
        assert_eq!(return_to_hand(&logic::Cost::from(crate::cost![1])), None);
    }
}

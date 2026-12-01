use crate::card_text;
use crate::events;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::attack::CREATURE
            .restriction(card_text::has::<terms::Creature>().of(events::Attack::ATTACKER)),
        events::attack::CONTROLS
            .restriction(card_text::has::<terms::OnBattlefield>().of(events::Attack::ATTACKER)),
        events::attack::UNTAPPED
            .restriction((!card_text::has::<terms::Tapped>()).of(events::Attack::ATTACKER)),
        events::attack::SUMMONING_SICK
            .restriction((!card_text::has::<terms::SummoningSick>()).of(events::Attack::ATTACKER)),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::terms;

    use crate::events;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, events::attack::CREATURE);
        assert_eq!(
            restrictions[0].condition,
            card_text::has::<terms::Creature>().of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[1].id, events::attack::CONTROLS);
        assert_eq!(
            restrictions[1].condition,
            card_text::has::<terms::OnBattlefield>().of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[2].id, events::attack::UNTAPPED);
        assert_eq!(
            restrictions[2].condition,
            (!card_text::has::<terms::Tapped>()).of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[3].id, events::attack::SUMMONING_SICK);
        assert_eq!(
            restrictions[3].condition,
            (!card_text::has::<terms::SummoningSick>()).of(events::Attack::ATTACKER)
        );
    }
}

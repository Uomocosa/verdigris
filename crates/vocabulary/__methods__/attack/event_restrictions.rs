use crate::events;
use crate::rules;
use crate::terms;

pub fn event_restrictions() -> Vec<rules::Restriction> {
    vec![
        events::attack::CREATURE
            .restriction(rules::has::<terms::Creature>().of(events::Attack::ATTACKER)),
        events::attack::CONTROLS
            .restriction(rules::has::<terms::OnBattlefield>().of(events::Attack::ATTACKER)),
        events::attack::UNTAPPED
            .restriction((!rules::has::<terms::Tapped>()).of(events::Attack::ATTACKER)),
        events::attack::SUMMONING_SICK
            .restriction((!rules::has::<terms::SummoningSick>()).of(events::Attack::ATTACKER)),
    ]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::events;
    use crate::rules;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, events::attack::CREATURE);
        assert_eq!(
            restrictions[0].condition,
            rules::has::<terms::Creature>().of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[1].id, events::attack::CONTROLS);
        assert_eq!(
            restrictions[1].condition,
            rules::has::<terms::OnBattlefield>().of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[2].id, events::attack::UNTAPPED);
        assert_eq!(
            restrictions[2].condition,
            (!rules::has::<terms::Tapped>()).of(events::Attack::ATTACKER)
        );
        assert_eq!(restrictions[3].id, events::attack::SUMMONING_SICK);
        assert_eq!(
            restrictions[3].condition,
            (!rules::has::<terms::SummoningSick>()).of(events::Attack::ATTACKER)
        );
    }
}

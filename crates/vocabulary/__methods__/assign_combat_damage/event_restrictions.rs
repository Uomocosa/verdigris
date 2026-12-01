use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::assign_combat_damage::ONLY_BLOCKERS.restriction(
            card_text::points_to::<logic::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::logic;

    use crate::events;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(
            restrictions[0].id,
            events::assign_combat_damage::ONLY_BLOCKERS
        );
        assert_eq!(
            restrictions[0].condition,
            card_text::points_to::<logic::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET)
        );
    }
}

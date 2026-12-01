use crate::events;
use crate::logic;
use crate::rules;

pub fn event_restrictions() -> Vec<rules::Restriction> {
    vec![
        events::assign_combat_damage::ONLY_BLOCKERS.restriction(
            rules::points_to::<logic::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use crate::logic;

    use crate::events;
    use crate::rules;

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
            rules::points_to::<logic::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET)
        );
    }
}

use crate::events;
use crate::logic;
use crate::terms;

pub fn lethal_damage() -> terms::Definition {
    terms::LETHAL_DAMAGE.definition(
        logic::Condition::ArgAtLeastRemainingToughness(events::AssignCombatDamage::AMOUNT)
            .of(events::AssignCombatDamage::TARGET),
    )
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::events;

    use super::lethal_damage;

    #[test]
    fn test_usage() {
        let definition = lethal_damage();
        assert_eq!(definition, terms::Definition::lethal_damage());
        assert_eq!(definition.id, terms::LETHAL_DAMAGE);
        assert_eq!(
            definition.condition,
            logic::Condition::ArgAtLeastRemainingToughness(events::AssignCombatDamage::AMOUNT)
                .of(events::AssignCombatDamage::TARGET)
        );
    }
}

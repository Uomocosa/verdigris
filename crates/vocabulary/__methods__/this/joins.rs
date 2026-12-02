use crate::events;
use crate::logic;
use crate::terms;

pub fn joins(_: terms::This, definition: terms::DefinitionId) -> terms::Modification {
    terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Definition(definition),
        change: terms::Change::Allow {
            holder: events::JoinCombatDamageStep::CREATURE.into(),
            when: logic::Condition::True,
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::FIRST_COMBAT_DAMAGE_STEP;
    use crate::THIS;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::joins;

    #[test]
    fn test_usage() {
        assert_eq!(
            joins(THIS, FIRST_COMBAT_DAMAGE_STEP),
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Definition(FIRST_COMBAT_DAMAGE_STEP),
                change: terms::Change::Allow {
                    holder: events::JoinCombatDamageStep::CREATURE.into(),
                    when: logic::Condition::True,
                },
            })
        );
    }
}

use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const ONLY_BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("510.1c/only-blockers");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct AssignCombatDamage {
    #[arg]
    pub target: Entity,
    #[arg]
    pub source: Entity,
    #[arg]
    pub amount: u32,
}

impl Event for AssignCombatDamage {
    const ID: terms::EventId = terms::EventId("510.1c/assign-combat-damage");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::SOURCE);

    #[atomic_delegate(AssignCombatDamage, Event)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::AssignCombatDamage;

    #[test]
    fn test_usage() {
        let target = Entity::from_raw_u32(1).unwrap();
        let source = Entity::PLACEHOLDER;
        let event = AssignCombatDamage {
            target,
            source,
            amount: 3,
        };
        assert_eq!(
            event.arg(AssignCombatDamage::TARGET),
            Some(logic::ArgValue::Entity(target))
        );
        assert_eq!(
            event.arg(AssignCombatDamage::SOURCE),
            Some(logic::ArgValue::Entity(source))
        );
        assert_eq!(
            AssignCombatDamage::ID,
            terms::EventId("510.1c/assign-combat-damage")
        );
        assert_eq!(
            AssignCombatDamage::HOLDER,
            terms::ArgRef::Arg(AssignCombatDamage::SOURCE)
        );
        let restrictions = AssignCombatDamage::restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, super::ONLY_BLOCKERS);
        assert_eq!(
            restrictions[0].condition,
            card_text::points_to::<logic::Blocking>(AssignCombatDamage::SOURCE)
                .of(AssignCombatDamage::TARGET)
        );
        assert_eq!(
            AssignCombatDamage::args(),
            &[
                AssignCombatDamage::TARGET,
                AssignCombatDamage::SOURCE,
                AssignCombatDamage::AMOUNT,
            ]
        );
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for restriction in AssignCombatDamage::restrictions() {
            let id = restriction.id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {:?} rule number not found in Comprehensive Rules",
                restriction.id,
            );
        }
    }
}

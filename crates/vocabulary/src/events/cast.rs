use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("601.2a/no-priority");
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-in-hand");
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-owned");
pub const NOT_A_LAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-a-land");
pub const SORCERY_TIMING: logic::RestrictionId =
    logic::RestrictionId::rule("601.2a/sorcery-timing");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Cast {
    #[arg]
    pub spell: Entity,
    #[arg]
    pub caster: terms::PlayerId,
}

impl Event for Cast {
    const ID: terms::EventId = terms::EventId("601.2a/cast");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::CASTER);
}

#[cfg(test)]
mod tests {
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use super::Cast;

    #[test]
    fn test_usage() {
        assert_eq!(Cast::ID, terms::EventId("601.2a/cast"));
        assert_eq!(Cast::HOLDER, terms::ArgRef::Arg(Cast::CASTER));
        assert_eq!(Cast::args(), &[Cast::SPELL, Cast::CASTER,]);
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            super::NO_PRIORITY,
            super::NOT_IN_HAND,
            super::NOT_OWNED,
            super::NOT_A_LAND,
            super::SORCERY_TIMING,
        ] {
            let id = id.to_string();
            if id.starts_with("test/") || id.starts_with("statics/") || id.starts_with("glossary/")
            {
                continue;
            }
            let (rule_number, _) = id.split_once('/').expect("restriction id cites its rule");
            assert!(
                RULES_TEXT.lines().any(|line| line.starts_with(&format!("{rule_number} "))
                    || line.starts_with(&format!("{rule_number}."))),
                "restriction {id:?} rule number not found in Comprehensive Rules",
            );
        }
    }
}

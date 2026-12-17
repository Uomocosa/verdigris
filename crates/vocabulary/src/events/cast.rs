use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the caster does not have priority (CR 601.2a).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("601.2a/no-priority");
/// Restriction: the card is not in the zone a normal cast allows (CR 601.2 "usually the hand";
/// CR 601.3 allows an effect to permit casting from another zone).
pub const NOT_IN_HAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-in-hand");
/// Restriction: the caster does not own the card (CR 601.2a).
pub const NOT_OWNED: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-owned");
/// Restriction: the card is a land (CR 601.2a).
pub const NOT_A_LAND: logic::RestrictionId = logic::RestrictionId::rule("601.2a/not-a-land");
/// Restriction: a sorcery is cast outside a main phase with an empty stack (CR 601.2a).
pub const SORCERY_TIMING: logic::RestrictionId =
    logic::RestrictionId::rule("601.2a/sorcery-timing");

/// The CR 601.2a cast game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Cast {
    #[arg]
    pub spell: Entity,
    #[arg(would_be_controller)]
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
    use super::NO_PRIORITY;
    use super::NOT_A_LAND;
    use super::NOT_IN_HAND;
    use super::NOT_OWNED;
    use super::SORCERY_TIMING;

    #[test]
    fn cast_args_are_bound() {
        assert_eq!(Cast::ID, terms::EventId("601.2a/cast"));
        assert_eq!(Cast::HOLDER, terms::ArgRef::Arg(Cast::CASTER));
        assert_eq!(Cast::args(), &[Cast::SPELL, Cast::CASTER,]);
    }
    #[test]
    fn cast_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            NO_PRIORITY,
            NOT_IN_HAND,
            NOT_OWNED,
            NOT_A_LAND,
            SORCERY_TIMING,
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

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

pub const NO_PRIORITY: rules::RestrictionId = rules::RestrictionId::rule("305.1/no-priority");
pub const NOT_IN_HAND: rules::RestrictionId = rules::RestrictionId::rule("305.1/not-in-hand");
pub const NOT_A_LAND_CARD: rules::RestrictionId =
    rules::RestrictionId::rule("305.1/not-a-land-card");
pub const NOT_MAIN_PHASE: rules::RestrictionId = rules::RestrictionId::rule("305.1/not-main-phase");
pub const STACK_NOT_EMPTY: rules::RestrictionId =
    rules::RestrictionId::rule("305.1/stack-not-empty");
pub const NOT_OWNED: rules::RestrictionId = rules::RestrictionId::rule("305.1/not-owned");
pub const NOT_OWN_TURN: rules::RestrictionId = rules::RestrictionId::rule("305.3/not-own-turn");
pub const NO_LAND_PLAYS_LEFT: rules::RestrictionId =
    rules::RestrictionId::rule("305.2/no-land-plays-left");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Play {
    #[arg]
    pub card: Entity,
    #[arg]
    pub player: players::PlayerId,
}

impl Event for Play {
    const ID: rules::EventId = rules::EventId("305.1/play");
    const HOLDER: rules::ArgRef = rules::ArgRef::Arg(Self::PLAYER);
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::rules::traits::event::Event;
    use crate::rules::traits::event_args::EventArgs;

    use super::Play;

    #[test]
    fn test_usage() {
        assert_eq!(Play::ID, rules::EventId("305.1/play"));
        assert_eq!(Play::HOLDER, rules::ArgRef::Arg(Play::PLAYER));
        assert_eq!(Play::args(), &[Play::CARD, Play::PLAYER,]);
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../docs/MagicCompRules-20250919.txt");
        for id in [
            super::NO_PRIORITY,
            super::NOT_IN_HAND,
            super::NOT_A_LAND_CARD,
            super::NOT_MAIN_PHASE,
            super::STACK_NOT_EMPTY,
            super::NOT_OWNED,
            super::NOT_OWN_TURN,
            super::NO_LAND_PLAYS_LEFT,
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

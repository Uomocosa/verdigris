use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::players;
use crate::rules;
use crate::rules::traits::event::Event;

pub const PRIORITY: rules::RestrictionId = rules::RestrictionId::rule("305.1/priority");
pub const FROM_HAND: rules::RestrictionId = rules::RestrictionId::rule("305.1/from-hand");
pub const LAND_CARD: rules::RestrictionId = rules::RestrictionId::rule("305.1/land-card");
pub const MAIN_PHASE: rules::RestrictionId = rules::RestrictionId::rule("305.1/main-phase");
pub const EMPTY_STACK: rules::RestrictionId = rules::RestrictionId::rule("305.1/empty-stack");
pub const OWNS: rules::RestrictionId = rules::RestrictionId::rule("305.1/owns");
pub const OWN_TURN: rules::RestrictionId = rules::RestrictionId::rule("305.3/own-turn");
pub const LAND_PLAYS: rules::RestrictionId = rules::RestrictionId::rule("305.2/land-plays");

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
            super::PRIORITY,
            super::FROM_HAND,
            super::LAND_CARD,
            super::MAIN_PHASE,
            super::EMPTY_STACK,
            super::OWNS,
            super::OWN_TURN,
            super::LAND_PLAYS,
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

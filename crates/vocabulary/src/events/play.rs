use crate::logic;
use crate::logic::event::Event;
use crate::terms;
use atomic_delegate_macros::atomic_delegate;
use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub const PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("305.1/priority");
pub const FROM_HAND: logic::RestrictionId = logic::RestrictionId::rule("305.1/from-hand");
pub const LAND_CARD: logic::RestrictionId = logic::RestrictionId::rule("305.1/land-card");
pub const MAIN_PHASE: logic::RestrictionId = logic::RestrictionId::rule("305.1/main-phase");
pub const EMPTY_STACK: logic::RestrictionId = logic::RestrictionId::rule("305.1/empty-stack");
pub const OWNS: logic::RestrictionId = logic::RestrictionId::rule("305.1/owns");
pub const OWN_TURN: logic::RestrictionId = logic::RestrictionId::rule("305.3/own-turn");
pub const LAND_PLAYS: logic::RestrictionId = logic::RestrictionId::rule("305.2/land-plays");

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Play {
    #[arg]
    pub card: Entity,
    #[arg]
    pub player: terms::PlayerId,
}

impl Event for Play {
    const ID: terms::EventId = terms::EventId("305.1/play");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PLAYER);

    #[atomic_delegate(Play, Event)]
    fn restrictions() -> Vec<terms::Restriction> {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use crate::HAND;

    use super::EMPTY_STACK;
    use super::FROM_HAND;
    use super::LAND_CARD;
    use super::LAND_PLAYS;
    use super::MAIN_PHASE;
    use super::OWN_TURN;
    use super::OWNS;
    use super::PRIORITY;
    use super::Play;

    #[test]
    fn test_usage() {
        assert_eq!(Play::ID, terms::EventId("305.1/play"));
        assert_eq!(Play::HOLDER, terms::ArgRef::Arg(Play::PLAYER));
        let restrictions = Play::restrictions();
        assert_eq!(restrictions.len(), 8);
        assert_eq!(restrictions[0].id, PRIORITY);
        assert_eq!(
            restrictions[0].condition,
            card_text::has_priority(Play::PLAYER)
        );
        assert_eq!(restrictions[1].id, LAND_CARD);
        assert_eq!(
            restrictions[1].condition,
            card_text::card_type(terms::CardType::Land).of(Play::CARD)
        );
        assert_eq!(restrictions[2].id, FROM_HAND);
        assert_eq!(
            restrictions[2].condition,
            card_text::in_zone(HAND, Play::PLAYER).of(Play::CARD)
        );
        assert_eq!(restrictions[3].id, MAIN_PHASE);
        assert_eq!(restrictions[3].condition, card_text::main_phase());
        assert_eq!(restrictions[4].id, EMPTY_STACK);
        assert_eq!(restrictions[4].condition, card_text::stack_empty());
        assert_eq!(restrictions[5].id, OWNS);
        assert_eq!(
            restrictions[5].condition,
            card_text::points_to::<terms::Owner>(Play::PLAYER).of(Play::CARD)
        );
        assert_eq!(restrictions[6].id, OWN_TURN);
        assert_eq!(
            restrictions[6].condition,
            card_text::active_player(Play::PLAYER)
        );
        assert!(restrictions[6].unwaivable);
        assert_eq!(restrictions[7].id, LAND_PLAYS);
        assert_eq!(
            restrictions[7].condition,
            card_text::land_play_available(Play::PLAYER)
        );
        assert!(!restrictions[7].unwaivable);
        assert!(
            Play::restrictions()
                .iter()
                .filter(|restriction| restriction.id != OWN_TURN)
                .all(|restriction| !restriction.unwaivable)
        );
        assert_eq!(Play::args(), &[Play::CARD, Play::PLAYER,]);
    }

    #[test]
    fn restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for restriction in Play::restrictions() {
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

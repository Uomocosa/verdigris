use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

/// Restriction: the creature has not been under its controller's control since their most
/// recent turn began (CR 602.5a).
pub const SUMMONING_SICK: logic::RestrictionId =
    logic::RestrictionId::rule("602.5a/controlled-since-turn-began");

/// Restriction: the activating player does not have priority (CR 117.1b).
pub const NO_PRIORITY: logic::RestrictionId = logic::RestrictionId::rule("117.1b/no-priority");

/// Restriction: the activating player is neither the permanent's controller nor, for a card
/// outside the battlefield, its owner (CR 602.2, 108.4, 108.4a).
pub const NOT_CONTROLLER: logic::RestrictionId = logic::RestrictionId::rule("602.2/not-controller");

/// Restriction: an ability that can be activated only as a sorcery is activated outside its
/// controller's main phase, with a nonempty stack, or on another player's turn (CR 602.5d, 307.5).
pub const SORCERY_TIMING: logic::RestrictionId =
    logic::RestrictionId::rule("602.5d/sorcery-timing");

/// Restriction: a {T} ability is activated while its permanent is tapped (CR 107.5).
pub const TAP_SYMBOL_ON_TAPPED: logic::RestrictionId =
    logic::RestrictionId::rule("107.5/tap-symbol-on-tapped");

/// Restriction: a {Q} ability is activated while its permanent is untapped (CR 107.6).
pub const UNTAP_SYMBOL_ON_UNTAPPED: logic::RestrictionId =
    logic::RestrictionId::rule("107.6/untap-symbol-on-untapped");

/// Restriction: a {T}/{Q} ability is activated while its permanent is not on the battlefield
/// (CR 107.5, 107.6, 110.1).
pub const PERMANENT_SYMBOL_OFF_BATTLEFIELD: logic::RestrictionId =
    logic::RestrictionId::rule("107.5/permanent-symbol-off-battlefield");

/// Restriction: an ability that may be activated only once each turn was already activated this
/// turn (CR 602.5b; 702.142a boast, 702.57b forecast).
pub const ONCE_EACH_TURN: logic::RestrictionId =
    logic::RestrictionId::rule("602.5b/once-each-turn");

/// Restriction: an ability that may be activated only once was already activated (CR 602.5b,
/// exhaust, 702.177a).
pub const ONCE: logic::RestrictionId = logic::RestrictionId::rule("602.5b/once");

/// Restriction: an "Activate only if ..." instruction's condition does not hold (CR 602.1b).
pub const ONLY_IF: logic::RestrictionId = logic::RestrictionId::rule("602.1b/only-if");

/// Restriction: a tap-others cost cannot be paid because other untapped creatures the
/// activator controls do not have enough total power between them (CR 702.122a, 118.3, 602.2).
pub const TAP_OTHERS_UNPAYABLE: logic::RestrictionId =
    logic::RestrictionId::rule("702.122a/tap-others-unpayable");

/// The CR 602.2 activate-ability game action: a player activates an activated ability of a
/// permanent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Activate {
    #[arg]
    pub permanent: Entity,
    #[arg(would_be_controller)]
    pub player: terms::PlayerId,
    /// How many tap ({T}) or untap ({Q}) symbols the activation cost includes
    /// (CR 107.5, 107.6); 0 or 1 in practice.
    #[arg]
    pub permanent_symbols: u32,
    /// The activated ability's position in the permanent's ordered list of activated abilities
    /// (602.5b: a use restriction follows that ability and object, even after a control change).
    #[arg]
    pub ability: u32,
}

impl Event for Activate {
    const ID: terms::EventId = terms::EventId("602.2/activate-ability");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::event::Event;
    use crate::logic::event_args::EventArgs;
    use crate::terms;

    use bevy::prelude::Entity;

    use super::Activate;
    use super::NO_PRIORITY;
    use super::NOT_CONTROLLER;
    use super::ONCE;
    use super::ONCE_EACH_TURN;
    use super::ONLY_IF;
    use super::PERMANENT_SYMBOL_OFF_BATTLEFIELD;
    use super::SORCERY_TIMING;
    use super::SUMMONING_SICK;
    use super::TAP_OTHERS_UNPAYABLE;
    use super::TAP_SYMBOL_ON_TAPPED;
    use super::UNTAP_SYMBOL_ON_UNTAPPED;

    #[test]
    fn activate_args_are_bound() {
        let permanent = Entity::PLACEHOLDER;
        let player = terms::PlayerId(Entity::PLACEHOLDER);
        let event = Activate {
            permanent,
            player,
            permanent_symbols: 1,
            ability: 2,
        };
        assert_eq!(
            event.arg(Activate::PERMANENT),
            Some(logic::ArgValue::Entity(permanent))
        );
        assert_eq!(
            event.arg(Activate::PLAYER),
            Some(logic::ArgValue::Player(player))
        );
        assert_eq!(
            event.arg(Activate::PERMANENT_SYMBOLS),
            Some(logic::ArgValue::Amount(1))
        );
        assert_eq!(
            event.arg(Activate::ABILITY),
            Some(logic::ArgValue::Amount(2))
        );
        assert_eq!(Activate::ID, terms::EventId("602.2/activate-ability"));
        assert_eq!(Activate::HOLDER, terms::ArgRef::Arg(Activate::PERMANENT));
        assert_eq!(
            Activate::args(),
            &[
                Activate::PERMANENT,
                Activate::PLAYER,
                Activate::PERMANENT_SYMBOLS,
                Activate::ABILITY
            ]
        );
    }
    #[test]
    fn activate_restriction_rule_numbers_occur_in_comprehensive_rules() {
        const RULES_TEXT: &str = include_str!("../../../../docs/MagicCompRules-20250919.txt");
        for id in [
            SUMMONING_SICK,
            NO_PRIORITY,
            NOT_CONTROLLER,
            SORCERY_TIMING,
            TAP_SYMBOL_ON_TAPPED,
            UNTAP_SYMBOL_ON_UNTAPPED,
            PERMANENT_SYMBOL_OFF_BATTLEFIELD,
            ONCE_EACH_TURN,
            ONCE,
            ONLY_IF,
            TAP_OTHERS_UNPAYABLE,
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

use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality;
use crate::legality::relations::__frogmyr_relation_candidate;
use crate::legality::relations::__frogmyr_relation_has;
use crate::legality::relations::__frogmyr_relation_object;
use crate::legality::relations::__frogmyr_relation_player;
use crate::legality::relations::__frogmyr_relation_violates;
use crate::legality::relations::__frogmyr_relation_waived;

const ATTACK: &str = events::Attack::ID.0;
const CREATURE: &str = events::attack::CREATURE.card;
const CONTROLS: &str = events::attack::CONTROLS.card;
const UNTAPPED: &str = events::attack::UNTAPPED.card;
const SUMMONING_SICK: &str = events::attack::SUMMONING_SICK.card;
const IS_CREATURE: &str = legality::DatalogLegality::CREATURE;
const IS_ON_BATTLEFIELD: &str = legality::DatalogLegality::ON_BATTLEFIELD;
const IS_TAPPED: &str = legality::DatalogLegality::TAPPED;
const IS_SUMMONING_SICK: &str = legality::DatalogLegality::SUMMONING_SICK;

/// 508.1a The active player chooses which creatures that they control, if any, will attack.
/// The chosen creatures must be untapped, they can’t also be battles, and each one must either
/// have haste or have been controlled by the active player continuously since the turn began.
///
/// # See also
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its
/// activation cost can’t be activated unless the creature has been under its controller’s
/// control continuously since their most recent turn began. A creature can’t attack unless it
/// has been under its controller’s control continuously since their most recent turn began.
/// This rule is informally called the “summoning sickness” rule.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 508.1c The active player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t attack, or that it can’t attack unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// attackers is illegal.
pub fn r508_1a_declare_attackers() -> Vec<frogmyr::Rule> {
    rules![
        candidate(ATTACK, C, P) <- object(C), player(P);
        violates(ATTACK, C, P, CREATURE) <- candidate(ATTACK, C, P), !has(C, IS_CREATURE), !waived(ATTACK, C, P, CREATURE);
        violates(ATTACK, C, P, CONTROLS) <- candidate(ATTACK, C, P), !has(C, IS_ON_BATTLEFIELD), !waived(ATTACK, C, P, CONTROLS);
        violates(ATTACK, C, P, UNTAPPED) <- candidate(ATTACK, C, P), has(C, IS_TAPPED), !waived(ATTACK, C, P, UNTAPPED);
        violates(ATTACK, C, P, SUMMONING_SICK) <- candidate(ATTACK, C, P), has(C, IS_SUMMONING_SICK), !waived(ATTACK, C, P, SUMMONING_SICK)
    ]
}

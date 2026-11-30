use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_has;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_object;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_player;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_waived;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const ATTACK: &str = events::Attack::ID.0;
#[cfg(test)]
const CREATURE: &str = events::attack::CREATURE.card;
#[cfg(test)]
const CONTROLS: &str = events::attack::CONTROLS.card;
#[cfg(test)]
const UNTAPPED: &str = events::attack::UNTAPPED.card;
#[cfg(test)]
const SUMMONING_SICK: &str = events::attack::SUMMONING_SICK.card;
#[cfg(test)]
const IS_CREATURE: &str = legality::DatalogLegality::CREATURE;
#[cfg(test)]
const IS_ON_BATTLEFIELD: &str = legality::DatalogLegality::ON_BATTLEFIELD;
#[cfg(test)]
const IS_TAPPED: &str = legality::DatalogLegality::TAPPED;
#[cfg(test)]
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
///
/// # Notes
///
/// The `CONTROLS` restriction reads “creatures that they control” (508.1a) as
/// `has::<OnBattlefield>()`: an attacker controlled by another player but on the battlefield
/// is not flagged. The `SUMMONING_SICK` restriction reads “each one must either have haste or
/// have been controlled … continuously since the turn began” (508.1a, 302.6, 702.10b) as an
/// unconditional `!has::<SummoningSick>()`: a creature with haste that is still summoning
/// sick is not exempted. Both gaps are shared with the vocabulary copy of these restrictions.
pub fn r508_1a_declare_attackers() -> Vec<rules::Restriction> {
    vec![
        events::attack::CREATURE
            .restriction(rules::has::<cards::Creature>().of(events::Attack::ATTACKER)),
        events::attack::CONTROLS
            .restriction(rules::has::<cards::OnBattlefield>().of(events::Attack::ATTACKER)),
        events::attack::UNTAPPED
            .restriction((!rules::has::<cards::Tapped>()).of(events::Attack::ATTACKER)),
        events::attack::SUMMONING_SICK
            .restriction((!rules::has::<cards::SummoningSick>()).of(events::Attack::ATTACKER)),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(ATTACK, C, P) <- object(C), player(P);
        violates(ATTACK, C, P, CREATURE) <- candidate(ATTACK, C, P), !has(C, IS_CREATURE), !waived(ATTACK, C, P, CREATURE);
        violates(ATTACK, C, P, CONTROLS) <- candidate(ATTACK, C, P), !has(C, IS_ON_BATTLEFIELD), !waived(ATTACK, C, P, CONTROLS);
        violates(ATTACK, C, P, UNTAPPED) <- candidate(ATTACK, C, P), has(C, IS_TAPPED), !waived(ATTACK, C, P, UNTAPPED);
        violates(ATTACK, C, P, SUMMONING_SICK) <- candidate(ATTACK, C, P), has(C, IS_SUMMONING_SICK), !waived(ATTACK, C, P, SUMMONING_SICK)
    ]
}

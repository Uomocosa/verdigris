use crate::HAND as HAND_ZONE;
use crate::cards;
use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_card_type;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_in_zone;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_object;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_owner;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_player;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_priority;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_stack_empty;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_step;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_waived;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const PLAY: &str = events::Play::ID.0;
#[cfg(test)]
const PRIORITY: &str = events::play::PRIORITY.card;
#[cfg(test)]
const LAND_CARD: &str = events::play::LAND_CARD.card;
#[cfg(test)]
const FROM_HAND: &str = events::play::FROM_HAND.card;
#[cfg(test)]
const MAIN_PHASE: &str = events::play::MAIN_PHASE.card;
#[cfg(test)]
const EMPTY_STACK: &str = events::play::EMPTY_STACK.card;
#[cfg(test)]
const OWNS: &str = events::play::OWNS.card;
#[cfg(test)]
const LAND: &str = "Land";
#[cfg(test)]
const HAND: &str = "Hand";
#[cfg(test)]
const PRECOMBAT_MAIN: &str = "PrecombatMain";
#[cfg(test)]
const POSTCOMBAT_MAIN: &str = "PostcombatMain";

/// 305.1. A player who has priority may play a land card from their hand during a main
/// phase of their turn when the stack is empty. Playing a land is a special action; it doesn’t
/// use the stack (see rule 116). Rather, the player simply puts the land onto the battlefield.
/// Since the land doesn’t go on the stack, it is never a spell, and players can’t respond to it
/// with instants or activated abilities.
///
/// # Notes
///
/// The `OWNS` restriction (`owner(C, P)`) is not in the 305.1 text quoted above, which says
/// only “a player … may play a land card from their hand”: a card in a player’s hand is not
/// necessarily owned by that player. The restriction is kept for parity with the vocabulary
/// copy and recorded here for a later decision.
pub fn r305_1_play() -> Vec<rules::Restriction> {
    vec![
        events::play::PRIORITY.restriction(rules::has_priority(events::Play::PLAYER)),
        events::play::LAND_CARD
            .restriction(rules::card_type(cards::CardType::Land).of(events::Play::CARD)),
        events::play::FROM_HAND
            .restriction(rules::in_zone(HAND_ZONE, events::Play::PLAYER).of(events::Play::CARD)),
        events::play::MAIN_PHASE.restriction(rules::main_phase()),
        events::play::EMPTY_STACK.restriction(rules::stack_empty()),
        events::play::OWNS.restriction(
            rules::points_to::<cards::Owner>(events::Play::PLAYER).of(events::Play::CARD),
        ),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        candidate(PLAY, C, P) <- object(C), player(P);
        violates(PLAY, C, P, PRIORITY) <- candidate(PLAY, C, P), !priority(P), !waived(PLAY, C, P, PRIORITY);
        violates(PLAY, C, P, LAND_CARD) <- candidate(PLAY, C, P), !card_type(C, LAND), !waived(PLAY, C, P, LAND_CARD);
        violates(PLAY, C, P, FROM_HAND) <- candidate(PLAY, C, P), !in_zone(C, HAND, P), !waived(PLAY, C, P, FROM_HAND);
        violates(PLAY, C, P, MAIN_PHASE) <- candidate(PLAY, C, P), !step(PRECOMBAT_MAIN), !step(POSTCOMBAT_MAIN), !waived(PLAY, C, P, MAIN_PHASE);
        violates(PLAY, C, P, EMPTY_STACK) <- candidate(PLAY, C, P), !stack_empty(P), !waived(PLAY, C, P, EMPTY_STACK);
        violates(PLAY, C, P, OWNS) <- candidate(PLAY, C, P), !owner(C, P), !waived(PLAY, C, P, OWNS)
    ]
}

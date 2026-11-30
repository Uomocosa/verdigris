use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality::relations::__frogmyr_relation_candidate;
use crate::legality::relations::__frogmyr_relation_card_type;
use crate::legality::relations::__frogmyr_relation_in_zone;
use crate::legality::relations::__frogmyr_relation_object;
use crate::legality::relations::__frogmyr_relation_owner;
use crate::legality::relations::__frogmyr_relation_player;
use crate::legality::relations::__frogmyr_relation_priority;
use crate::legality::relations::__frogmyr_relation_stack_empty;
use crate::legality::relations::__frogmyr_relation_step;
use crate::legality::relations::__frogmyr_relation_violates;
use crate::legality::relations::__frogmyr_relation_waived;

const PLAY: &str = events::Play::ID.0;
const PRIORITY: &str = events::play::PRIORITY.card;
const LAND_CARD: &str = events::play::LAND_CARD.card;
const FROM_HAND: &str = events::play::FROM_HAND.card;
const MAIN_PHASE: &str = events::play::MAIN_PHASE.card;
const EMPTY_STACK: &str = events::play::EMPTY_STACK.card;
const OWNS: &str = events::play::OWNS.card;
const LAND: &str = "Land";
const HAND: &str = "Hand";
const PRECOMBAT_MAIN: &str = "PrecombatMain";
const POSTCOMBAT_MAIN: &str = "PostcombatMain";

/// 305.1. A player who has priority may play a land card from their hand during a main
/// phase of their turn when the stack is empty. Playing a land is a special action; it doesn’t
/// use the stack (see rule 116). Rather, the player simply puts the land onto the battlefield.
/// Since the land doesn’t go on the stack, it is never a spell, and players can’t respond to it
/// with instants or activated abilities.
pub fn r305_1_play() -> Vec<frogmyr::Rule> {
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

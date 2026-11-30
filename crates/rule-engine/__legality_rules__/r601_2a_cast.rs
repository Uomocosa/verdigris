use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality::relations::__frogmyr_relation_active;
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

const CAST: &str = events::Cast::ID.0;
const PRIORITY: &str = events::cast::PRIORITY.card;
const FROM_HAND: &str = events::cast::FROM_HAND.card;
const OWNS: &str = events::cast::OWNS.card;
const NOT_A_LAND: &str = events::cast::NOT_A_LAND.card;
const TIMING: &str = events::cast::TIMING.card;
const LAND: &str = "Land";
const INSTANT: &str = "Instant";
const HAND: &str = "Hand";
const PRECOMBAT_MAIN: &str = "PrecombatMain";
const POSTCOMBAT_MAIN: &str = "PostcombatMain";

/// 601.2a To propose the casting of a spell, a player first moves that card (or that copy of a
/// card) from where it is to the stack. It becomes the topmost object on the stack. It has all
/// the characteristics of the card (or the copy of a card) associated with it, and that player
/// becomes its controller. Any continuous effects that modify the characteristics of the spell
/// as you start casting it begin as it is put on the stack (see rule 611.2f). The spell remains
/// on the stack until it resolves, it’s countered, or a rule or effect moves it elsewhere.
///
/// # See also
///
/// 117.1a A player may cast an instant spell any time they have priority. A player may cast a
/// noninstant spell during their main phase any time they have priority and the stack is empty.
///
/// 601.2e The game checks to see if the proposed spell can legally be cast. If the proposed
/// spell is illegal, the game returns to the moment before the casting of that spell was
/// proposed (see rule 732, “Handling Illegal Actions”).
pub fn r601_2a_cast() -> Vec<frogmyr::Rule> {
    rules![
        candidate(CAST, C, P) <- object(C), player(P);
        violates(CAST, C, P, PRIORITY) <- candidate(CAST, C, P), !priority(P), !waived(CAST, C, P, PRIORITY);
        violates(CAST, C, P, FROM_HAND) <- candidate(CAST, C, P), !in_zone(C, HAND, P), !waived(CAST, C, P, FROM_HAND);
        violates(CAST, C, P, OWNS) <- candidate(CAST, C, P), !owner(C, P), !waived(CAST, C, P, OWNS);
        violates(CAST, C, P, NOT_A_LAND) <- candidate(CAST, C, P), card_type(C, LAND);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !step(PRECOMBAT_MAIN), !step(POSTCOMBAT_MAIN), !waived(CAST, C, P, TIMING);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !stack_empty(P), !waived(CAST, C, P, TIMING);
        violates(CAST, C, P, TIMING) <- candidate(CAST, C, P), !card_type(C, INSTANT), !active(P), !waived(CAST, C, P, TIMING)
    ]
}

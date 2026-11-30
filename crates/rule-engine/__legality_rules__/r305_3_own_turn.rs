use frogmyr::rules;
use vocabulary::rules::traits::event::Event;

use crate::events;
use crate::legality::relations::__frogmyr_relation_active;
use crate::legality::relations::__frogmyr_relation_candidate;
use crate::legality::relations::__frogmyr_relation_violates;

const PLAY: &str = events::Play::ID.0;
const OWN_TURN: &str = events::play::OWN_TURN.card;

/// 305.3. A player can’t play a land, for any reason, if it isn’t their turn. Ignore any part
/// of an effect that instructs a player to do so.
pub fn r305_3_own_turn() -> Vec<frogmyr::Rule> {
    rules![
        violates(PLAY, C, P, OWN_TURN) <- candidate(PLAY, C, P), !active(P)
    ]
}

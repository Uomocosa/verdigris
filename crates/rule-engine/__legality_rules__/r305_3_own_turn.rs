use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_active;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_violates;
#[cfg(test)]
use frogmyr::rules;
#[cfg(test)]
use vocabulary::rules::traits::event::Event;

#[cfg(test)]
const PLAY: &str = events::Play::ID.0;
#[cfg(test)]
const OWN_TURN: &str = events::play::NOT_OWN_TURN.card;

/// 305.3. A player can’t play a land, for any reason, if it isn’t their turn. Ignore any part
/// of an effect that instructs a player to do so.
pub fn r305_3_own_turn() -> Vec<rules::Restriction> {
    vec![
        events::play::NOT_OWN_TURN
            .restriction(rules::active_player(events::Play::PLAYER))
            .unwaivable(),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        violates(PLAY, C, P, OWN_TURN) <- candidate(PLAY, C, P), !active(P)
    ]
}

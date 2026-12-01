use crate::events;
use crate::rules;

#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_candidate;
#[cfg(test)]
use crate::legality::relations::__frogmyr_relation_land_play_available;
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
const LAND_PLAYS: &str = events::play::NO_LAND_PLAYS_LEFT.card;

/// 305.2. A player can normally play one land during their turn; however, continuous effects
/// may increase this number.
///
/// # See also
///
/// 305.2a To determine whether a player can play a land, compare the number of lands the
/// player can play this turn with the number of lands they have already played this turn
/// (including lands played as special actions and lands played during the resolution of spells
/// and abilities). If the number of lands the player can play is greater, the play is legal.
///
/// 305.2b A player can’t play a land, for any reason, if the number of lands the player can
/// play this turn is equal to or less than the number of lands they have already played this
/// turn. Ignore any part of an effect that instructs a player to do so.
pub fn r305_2_land_plays() -> Vec<rules::Restriction> {
    vec![
        events::play::NO_LAND_PLAYS_LEFT
            .restriction(rules::land_play_available(events::Play::PLAYER)),
    ]
}

#[cfg(test)]
pub fn expected() -> Vec<frogmyr::Rule> {
    rules![
        violates(PLAY, C, P, LAND_PLAYS) <- candidate(PLAY, C, P), !land_play_available(P), !waived(PLAY, C, P, LAND_PLAYS)
    ]
}

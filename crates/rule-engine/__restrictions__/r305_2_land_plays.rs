use crate::rules::prelude::*;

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
    vec![forbid(!Play::PLAYER.can_play_a_land()).citing(play::NO_LAND_PLAYS_LEFT)]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;

    use super::*;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let restrictions = r305_2_land_plays();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, play::NO_LAND_PLAYS_LEFT);
        assert_eq!(restrictions[0].condition, !!Play::PLAYER.can_play_a_land());
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Play::ID, X, Y, play::NO_LAND_PLAYS_LEFT)
                <- candidate(Play::ID, X, Y), !land_play_available(Y),
                   !waived(Play::ID, X, Y, play::NO_LAND_PLAYS_LEFT)
        ];
        assert_datalog!(r305_2_land_plays(), datalog_rules);
    }
}

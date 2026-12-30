use crate::rules::prelude::*;

/// 305.3. A player can’t play a land, for any reason, if it isn’t their turn. Ignore any part
/// of an effect that instructs a player to do so.
pub fn r305_3_own_turn() -> Vec<rules::Restriction> {
    vec![forbid(!Play::PLAYER.is_active()).citing(play::NOT_OWN_TURN).unwaivable()]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;

    use super::*;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let restrictions = r305_3_own_turn();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, play::NOT_OWN_TURN);
        assert_eq!(restrictions[0].condition, !!Play::PLAYER.is_active());
        assert!(restrictions[0].unwaivable);
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Play::ID, X, Y, play::NOT_OWN_TURN)
                <- candidate(Play::ID, X, Y), !active(Y)
        ];
        assert_datalog!(r305_3_own_turn(), datalog_rules);
    }
}

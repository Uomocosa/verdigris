use crate::prelude::*;

/// 702.179a
///
/// Start your engines! is a static ability. If a player controls a permanent with start
/// your engines! and that player has no speed, their speed becomes 1. This is a state-based action.
/// See rule 704.
///
/// # Restates
///
/// 702.179b Players do not have speed until a rule or effect sets their speed to a specific value.
///
/// 702.179c If a player has no speed and they are instructed to increase their speed by a certain
/// value, their speed becomes that value.
///
/// 702.179d There is an inherent triggered ability associated with a player having 1 or more speed.
/// This ability has no source and is controlled by that player. That ability is “Whenever one or
/// more opponents lose life during your turn, if your speed is less than 4, your speed increases by
/// 1. This ability triggers only once each turn.”
///
/// 702.179e Rules and effects may refer to whether a player has “max speed.” A player has max speed
/// if their speed is 4.
///
/// 702.179f Some effects refer to a player’s speed. If that player has no speed, their speed is 0
/// for the purpose of an effect that refers to speed.
///
/// # Notes
///
/// The state-based action is written here (`state_based(..)`, 702.179a): the one
/// generic reader in the state-based pass (`r704_3_state_based_abilities`) performs
/// it for the permanent's controller, once per player however many permanents with
/// start your engines! that player controls. The inherent ability of 702.179d is
/// `r702_179d_speed_increases`, once each turn. Speed is held on the player entity
/// (`terms::Speed`): "has no speed" (`!YOU.has_speed()`, 702.179b) is the absence
/// of that component, not speed 0, which no speed reads as only for an effect that
/// refers to speed (702.179f) through the `speed()` quantity.
#[keyword("702.179/start-your-engines")]
pub fn start_your_engines() -> logic::Keyword {
    state_based(!YOU.has_speed(), YOU.increase_speed(1))
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::terms;

    use super::start_your_engines;

    #[test]
    fn test_usage() {
        let keyword = start_your_engines();
        assert_eq!(keyword.id, terms::KeywordId("702.179/start-your-engines"));
        let abilities = keyword.abilities();
        assert_eq!(abilities.len(), 1);
        let terms::Modification::StateBased(state_based) = &abilities[0] else {
            panic!("start your engines! is a state-based action (702.179a)");
        };
        assert_eq!(state_based.when, !YOU.has_speed());
        assert_eq!(
            state_based.then.kind,
            terms::EffectKind::IncreaseSpeed(terms::Amount::Fixed(1)),
            "702.179c: a player with no speed instructed to increase their speed by 1 has speed 1"
        );
    }
}

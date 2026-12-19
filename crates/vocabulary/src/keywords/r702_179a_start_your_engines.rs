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
/// Start your engines! is a marker keyword here: `r704_5z_start_your_engines`
/// announces `IncreaseSpeed` for a controller with no speed, and the inherent
/// ability of 702.179d is `r702_179d_speed_increases`, once each turn. Speed is
/// held on the player entity (`terms::Speed`); no speed reads as 0 (702.179f)
/// through the `speed()` quantity.
#[must_use]
pub fn start_your_engines() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.179/start-your-engines");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::start_your_engines;

    #[test]
    fn test_usage() {
        assert_eq!(
            start_your_engines().id,
            terms::KeywordId("702.179/start-your-engines")
        );
        assert_eq!(
            start_your_engines().abilities(),
            Vec::<terms::Modification>::new()
        );
    }
}

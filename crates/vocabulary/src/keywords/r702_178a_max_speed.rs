use crate::prelude::*;

/// 702.178a A max speed ability is a special kind of static ability. “Max speed — [Ability]” means
/// “As long as your speed is 4, this object has ‘[Ability].’” See rule 702.179, “Start Your
/// Engines!”
///
/// # See also
///
/// 702.178b If an ability granted by a max speed ability states which zones it functions from, the
/// max speed ability that grants that ability functions from those zones. (See rule 113.6c.)
///
/// # Notes
///
/// The granted ability may be any ability (702.178a: “this object has ‘[Ability].’”):
/// it applies as long as the controller's speed is 4, through the `speed()`
/// quantity (no speed reads as 0, 702.179f), on this object creature or not.
/// `THIS.has(..)` copies a zone the granted ability states (702.178b, 113.6b) onto
/// the granting continuous ability, and `r611_3a` spawns its effect for a source (and
/// this object) in that zone: Loxodon Surveyor's graveyard activated ability works
/// from the graveyard at speed 4 (test in `r702_179d`). A granted keyword names no
/// single stated zone here, so none is copied for it.
#[keyword("702.178/max-speed")]
pub fn max_speed(ability: logic::Ability) -> logic::Keyword {
    THIS.has(ability).as_long_as(speed().of(YOU).is(exactly(4)))
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::keywords::flying;

    use super::max_speed;

    #[test]
    fn test_usage() {
        let max_speed_flying = max_speed(logic::Ability::from(flying()));
        assert_eq!(max_speed_flying.id, terms::KeywordId("702.178/max-speed"));
        assert_eq!(max_speed_flying.abilities().len(), 1);
    }
}

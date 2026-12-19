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
/// Only the keyword-grant form is modelled (`max_speed(flying())`): the granted
/// keyword applies as long as the controller's speed is 4, through the `speed()`
/// quantity (no speed reads as 0, 702.179f). A max speed ability granting an
/// activated or triggered ability, and 702.178b's zone rule for such abilities,
/// wait for a card that needs them.
#[must_use]
pub fn max_speed(keyword: logic::Keyword) -> logic::Keyword {
    logic::Keyword::from_params(ID, keyword, |keyword| abilities(keyword.clone()))
}

const ID: terms::KeywordId = terms::KeywordId("702.178/max-speed");

fn abilities(keyword: logic::Keyword) -> Vec<terms::Modification> {
    modifications![this().gain(keyword).as_long_as(speed().of(YOU).is(exactly(4)))]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::keywords::flying;

    use super::max_speed;

    #[test]
    fn test_usage() {
        let max_speed_flying = max_speed(flying());
        assert_eq!(max_speed_flying.id, terms::KeywordId("702.178/max-speed"));
        assert_eq!(max_speed_flying.abilities().len(), 1);
    }
}

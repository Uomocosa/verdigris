use crate::prelude::*;

/// 702.131a
///
/// Ascend on an instant or sorcery spell represents a spell ability. It means “If you
/// control ten or more permanents and you don’t have the city’s blessing, you get the city’s
/// blessing for the rest of the game.”
///
/// 702.131b Ascend on a permanent represents a static ability. It means “Any time you control ten
/// or more permanents and you don’t have the city’s blessing, you get the city’s blessing for the
/// rest of the game.”
///
/// # See also
///
/// 702.131c The city’s blessing is a designation that has no rules meaning other than to act as a
/// marker that other rules and effects can identify. Any number of players may have the city’s
/// blessing at the same time.
///
/// 702.131d After a player gets the city’s blessing, continuous effects are reapplied before the
/// game checks to see if the game state or preceding events have matched any trigger conditions.
///
/// # Notes
///
/// Ascend is a marker keyword here: its presence on a permanent is checked by
/// `r702_131b_ascend` and on a resolving spell by `r702_131a_ascend`, which announce
/// `BecomeDesignation` for the city's blessing (`CITYS_BLESSING`) on the controller, who
/// holds it in their `Designations` for the rest of the game. 702.131d holds because
/// continuous effects are recomputed from current state every pass, so a blessing granted
/// this pass is seen by the next static-effects pass before triggers are checked.
#[must_use]
pub fn ascend() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.131/ascend");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ascend;

    #[test]
    fn test_usage() {
        assert_eq!(ascend().id, terms::KeywordId("702.131/ascend"));
        assert_eq!(ascend().abilities(), Vec::<terms::Modification>::new());
    }
}

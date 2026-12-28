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
/// Both halves are written as text here. On an instant or sorcery spell the blessing is a
/// spell ability at the place the card lists `ascend` (`spell_ability`, 608.2c):
/// Secrets of the Golden City and Expel from Orazca print ascend first, so a resolving spell
/// therefore holds the blessing before the rest of it
/// resolves (“If you have the city's blessing, draw three cards instead”), and a spell that
/// doesn't resolve grants nothing (608.2b). Only an instant or sorcery resolution performs a
/// spell ability, so a permanent spell carrying ascend grants nothing as a spell; its
/// permanent half below applies once it is on the battlefield. On a permanent the blessing
/// is an any-time static ability (`any_time(..)`, 702.131b): the one engine rule in the
/// settle slot (`r702_131b_ascend`) performs it whenever the condition holds for the
/// permanent's controller. The blessing itself is the `CITYS_BLESSING` designation on the
/// controller, held for the rest of the game; 702.131d holds because continuous effects are
/// reapplied in the layers pass later in the same settle, before triggers are checked.
#[keyword("702.131/ascend")]
pub fn ascend() -> logic::Keyword {
    spell_ability(
        YOU.get(CITYS_BLESSING).for_the_rest_of_the_game().if_(ten_permanents_and_no_blessing()),
    );
    any_time(
        ten_permanents_and_no_blessing(),
        YOU.get(CITYS_BLESSING).for_the_rest_of_the_game(),
    )
}

/// “You control ten or more permanents and you don’t have the city’s blessing” (702.131a/b).
fn ten_permanents_and_no_blessing() -> logic::Condition {
    count(permanent() & controlled_by(YOU)).is(at_least(10)) & !YOU.is(CITYS_BLESSING)
}

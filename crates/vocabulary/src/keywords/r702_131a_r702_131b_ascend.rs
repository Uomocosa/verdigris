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
/// spell ability before the spell's own instructions (`Modification::SpellBefore`, the
/// 702.174j shape): a resolving spell therefore holds the blessing before the rest of it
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
    spell_ability_before(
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

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::ascend;
    use super::ten_permanents_and_no_blessing;

    #[test]
    fn test_usage() {
        let keyword = ascend();
        assert_eq!(keyword.id, terms::KeywordId("702.131/ascend"));
        let abilities = keyword.abilities();
        assert_eq!(abilities.len(), 2);
        let terms::Modification::SpellBefore(spell) = &abilities[0] else {
            panic!("ascend's spell half is a spell ability before the spell's own instructions");
        };
        let terms::EffectKind::Conditional { when, then, .. } = &spell.kind else {
            panic!("the spell half happens only if the condition holds");
        };
        assert_eq!(*when, ten_permanents_and_no_blessing());
        assert_eq!(
            **then,
            terms::EffectKind::BecomeDesignation(terms::Designation("702.131/citys-blessing"))
        );
        assert_eq!(spell.object, Some(terms::arg_ref::YOU));
        assert_eq!(spell.affected, None);
        assert_eq!(spell.duration, terms::Duration::UntilEndOfGame);
        let terms::Modification::AnyTime(any_time) = &abilities[1] else {
            panic!("ascend's permanent half performs any time the condition holds");
        };
        assert_eq!(any_time.when, ten_permanents_and_no_blessing());
        assert_eq!(
            any_time.then.kind,
            terms::EffectKind::BecomeDesignation(terms::Designation("702.131/citys-blessing"))
        );
        assert_eq!(any_time.then.object, Some(terms::arg_ref::YOU));
        assert_eq!(any_time.then.affected, None);
        assert_eq!(any_time.then.duration, terms::Duration::UntilEndOfGame);
    }
}

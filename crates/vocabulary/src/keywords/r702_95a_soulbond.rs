use crate::prelude::*;

/// 702.95a
///
/// Soulbond is a keyword that represents two triggered abilities. “Soulbond” means “When
/// this creature enters, if you control both this creature and another creature and both are
/// unpaired, you may pair this creature with another unpaired creature you control for as long as
/// both remain creatures on the battlefield under your control” and “Whenever another creature you
/// control enters, if you control both that creature and this one and both are unpaired, you may
/// pair that creature with this creature for as long as both remain creatures on the battlefield
/// under your control.”
///
/// # Restates
///
/// 702.95b A creature becomes “paired” with another as the result of a soulbond ability.
/// Abilities may refer to a paired creature, the creature another creature is paired with, or
/// whether a creature is paired. An “unpaired” creature is one that is not paired.
///
/// 702.95c When the soulbond ability resolves, if either object that would be paired is no longer
/// a creature, no longer on the battlefield, or no longer under the control of the player who
/// controls the soulbond ability, neither object becomes paired.
///
/// 702.95d A creature can be paired with only one other creature.
///
/// 702.95e A paired creature becomes unpaired if any of the following occur: another player gains
/// control of it or the creature it’s paired with; it or the creature it’s paired with stops being
/// a creature; or it or the creature it’s paired with leaves the battlefield.
///
/// 603.4. A triggered ability may read “When/Whenever/At [trigger event], if [condition],
/// [effect].” When the trigger event occurs, the ability checks whether the stated condition is
/// true. The ability triggers only if it is; otherwise it does nothing. If the ability triggers,
/// it checks the stated condition again as it resolves. If the condition isn’t true at that time,
/// the ability is removed from the stack and does nothing. Note that this mirrors the check for
/// legal targets. This rule is referred to as the “intervening ‘if’ clause” rule. (The word “if”
/// has only its normal English meaning anywhere else in the text of a card; this rule only applies
/// to an “if” that immediately follows a trigger condition.)
///
/// # Notes
///
/// 608.2d: the creature to pair with is chosen as the ability resolves, not targeted
/// (115.10a). 702.95b–e are performed by `r702_95a_soulbond` (making the pair) and
/// `r702_95e_paired_creature_becomes_unpaired` (ending it).
#[must_use]
pub fn soulbond() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.95/soulbond");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        when(
            THIS.provided(ENTER)
                .if_(count(creature() & controlled_by(YOU) & unpaired()).is(at_least(2))),
            |_| {
                YOU.may(
                    choose(1, another_creature() & controlled_by(YOU) & unpaired())
                        .then(|chosen| pair(chosen.object(), THIS)),
                )
            },
        ),
        whenever(
            (another_creature() & controlled_by(YOU))
                .provided(ENTER)
                .if_with(|entered| { unpaired().of(THIS) & unpaired().of(entered.new_object()) }),
            |entered| YOU.may(pair(entered.new_object(), THIS)),
        ),
    ]
}

use crate::prelude::*;

/// 702.21a Ward is a triggered ability.
///
/// Ward [cost] means “Whenever this permanent becomes the target of a spell or ability an opponent
/// controls, counter that spell or ability unless that player pays [cost].”
///
/// # Restates
///
/// 702.21b Some ward abilities include an X in their cost and state what X is equal to. This value
/// is determined at the time the ability resolves, not locked in as the ability triggers.
#[must_use]
pub fn ward(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.21/ward");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(BECOME_TARGET & spell_or_ability().controlled_by(OPPONENT)),
        move |targeted| {
            let that_player = targeted.spell_or_ability().controller();
            counter(targeted.spell_or_ability()).unless(that_player.pay(cost))
        },
    )]
}

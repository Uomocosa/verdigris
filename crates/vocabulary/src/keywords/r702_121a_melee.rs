use crate::prelude::*;

/// 702.121a Melee is a triggered ability. “Melee” means “Whenever this creature attacks, it gets
/// +1/+1 until end of turn for each opponent you attacked with a creature this combat.”
///
/// # Restates
///
/// 702.121b If a creature has multiple instances of melee, each triggers separately.
///
/// # Notes
///
/// 508.6 counts declared attacks per attacked player, so two creatures attacking the same opponent
/// add one to the bonus, not two. 508.4: a creature put onto the battlefield attacking never
/// “attacked”, so it writes `BecomeAttacking` rather than `Attack` and does not add to the count.
/// 608.2h: the count is read when the triggered ability resolves. 608.2i is not modelled: the
/// subject filter asks about current characteristics, so an attacker that stopped being a creature
/// after it attacked would not be counted here, and `WasRow` only stores Power/Toughness/Zone.
/// 702.121b: two identical instances on one creature are still indistinguishable - `replacements`
/// keeps one change per source and `ReplacementInstance` equality cannot tell them apart.
#[keyword("702.121/melee")]
pub fn melee() -> logic::Keyword {
    whenever(THIS.provided(ATTACK), |_| {
        THIS.get(count(opponents_attacked()) * pt!(+1, +1)).until_end_of_turn()
    })
}

/// “Opponent you attacked with a creature this combat” (702.121a): the players who were
/// the defending player of one of your creatures' attacks this combat (508.6).
fn opponents_attacked() -> logic::Filter {
    player()
        & controlled_by(OPPONENT)
        & happened((creature() & controlled_by(YOU)).provided(ATTACK))
            .at(ATTACKED_PLAYER)
            .this_combat()
}

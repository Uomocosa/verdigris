use crate::prelude::*;

/// 702.116a
///
/// Myriad is a triggered ability that may also create a delayed triggered ability. “Myriad”
/// means “Whenever this creature attacks, for each opponent other than defending player, you
/// may create a token that’s a copy of this creature that’s tapped and attacking that player or
/// a planeswalker they control. If one or more tokens are created this way, exile the tokens at
/// end of combat.”
///
/// # Restates
///
/// 702.116b If a creature has multiple instances of myriad, each triggers separately.
///
/// # Notes
///
/// One “you may” per opponent other than the defending player (608.2d: the choices are made
/// while the effect is applied, one per round of the `for_each`), each creating that round's
/// token tapped and attacking that round's player (508.4). The delayed exile is created with
/// its token, inside that round's “may”, as one delayed triggered ability per token instead
/// of the one for all the tokens the quoted sentence describes; the same tokens are exiled
/// at end of combat either way.
///
/// “or a planeswalker they control” is not modelled: attacking names a player only
/// (`cards::Attacking` holds a player), so the choice 508.4 offers — “its controller chooses
/// which defending player, planeswalker a defending player controls, or battle a defending
/// player protects it’s attacking” — is missing for these tokens. 802.2’s several defending
/// players are not modelled either (506.2, 507.1 name exactly one defending player in this
/// engine), so “other than defending player” excludes that one player
/// (`OPPONENT.other_than(DEFENDING_PLAYER)`). 702.116b: two identical instances on one
/// creature are indistinguishable here, as with melee (702.121a).
#[keyword("702.116/myriad")]
pub fn myriad() -> logic::Keyword {
    whenever(THIS.provided(ATTACK), |_| {
        for_each(OPPONENT.other_than(DEFENDING_PLAYER), |opponent| {
            YOU.may(
                create(1, copy_of(THIS))
                    .tapped()
                    .attacking(opponent)
                    .then(|tokens| delayed(at(the_next(END_OF_COMBAT), |_| exile(tokens)))),
            )
        })
    })
}

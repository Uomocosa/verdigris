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
/// The token count is the opponents minus the one defending player (506.2, 507.1 name exactly
/// one defending player in this engine): 802.2’s several defending players are not modelled,
/// so “other than defending player” is a count of `opponents - 1` and the tokens pair with
/// those opponents in turn order (`ArgRef::OtherOpponents`). “or a planeswalker they control”
/// is not modelled: `cards::Attacking` holds only a player (506.2’s note in `r508_1a`), so a
/// token always attacks the player itself. The “you may” is one choice for all the tokens
/// together (603.5, 608.2d), not one per opponent. 702.116b: two identical instances on one
/// creature are indistinguishable here, as with melee (702.121a).
#[must_use]
pub fn myriad() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.116/myriad");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(ATTACK), |_| {
        YOU.may(
            creates_copy_of(count(player() & controlled_by(OPPONENT)) - 1, THIS)
                .enters_tapped()
                .then(|created| {
                    attack_with(created.tokens(), terms::ArgRef::OtherOpponents)
                        & delayed(at(the_next(END_OF_COMBAT), move |_| {
                            exile_objects(created.tokens())
                        }))
                }),
        )
    })]
}

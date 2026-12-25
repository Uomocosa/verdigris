use crate::prelude::*;

/// 702.85a
///
/// Cascade is a triggered ability that functions only while the spell with cascade is on the
/// stack. “Cascade” means “When you cast this spell, exile cards from the top of your
/// library until you exile a nonland card whose mana value is less than this spell’s mana
/// value. You may cast that card without paying its mana cost if the resulting spell’s mana
/// value is less than this spell’s mana value. Then put all cards exiled this way that weren’t
/// cast on the bottom of your library in a random order.”
///
/// # See also
///
/// 702.85b If an effect allows a player to take an action with one or more of the exiled
/// cards “as you cascade,” the player may take that action after they have finished exiling
/// cards due to the cascade ability. This action is taken before choosing whether to cast the
/// last exiled card or, if no appropriate card was exiled, before putting the exiled cards on
/// the bottom of their library in a random order.
///
/// 702.85c If a spell has multiple instances of cascade, each triggers separately.
///
/// # Notes
///
/// The exiling is the general exile-from-the-top-until piece (701.13a, performed by
/// `r701_13a_exile_from_top`): it exiles until a nonland card whose mana value is less than
/// this spell’s turns up. This spell is on the stack when the ability resolves, so its mana
/// value includes the chosen X (202.3e: "X is treated as the number chosen for it while the
/// object is on the stack"). The follow-up may cast the last card exiled without paying its
/// mana cost (118.9, through the general cast during resolution, 608.2g), only if the
/// resulting spell’s mana value is less: cast without paying, X is 0 (107.3b: "the only legal
/// choice for X is 0"), so the comparison reads the card's mana value as it is in exile. The
/// condition also carries the stop condition's nonland half, so no cast is offered when no
/// card turned up. What
/// follows the cast — putting all cards exiled this way that weren't cast on the bottom in a
/// random order (701.24a, through the seeded `GameRng` when the put is performed, 401.4) —
/// waits for the cast to finish (601.2i) in the resolution hold the untargeted choice and
/// search share (`ResolutionMayState::answer_choose`), released by
/// `Did<CastDuringResolution>`: a declined cast and a cast returned before it completed
/// (732.1) report not cast, so their cards join the bottom. 702.85b’s “as you cascade”
/// actions have no card yet: no effect offers one, so there is no action to take before the
/// cast choice. Casting the found card goes through the ordinary casting stages (601.2c
/// targets, 601.2f total cost, 601.2h payment): its own additional costs are offered
/// (601.2b), and cost increases and reductions apply to the free cast (118.9d, 601.2f).
///
/// The second comparison reads the found card in exile, where a split card's mana value is
/// determined from the combined mana costs of its halves (202.3d), not from the half chosen
/// for the resulting spell: a resulting spell cast as a half whose mana value is not less
/// than this spell's would still be offered today. No cascade spell and split card in the
/// pool reach that case (the only split card is Wear // Tear, halves {1}{R} and {W}; grep
/// `cards::split` in `testing/cards/`), so excluding such a half's cast needs a legality
/// rule first.
#[keyword("702.85/cascade")]
pub fn cascade() -> logic::Keyword {
    let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
    whenever(THIS.provided(CAST), move |_| {
        exile_from_top_of(LIBRARY)
            .until(!card_type(LAND) & mana_value().is(less_than(mana_value().of(THIS))))
            .then(|exiled| {
                YOU.may(
                    cast_without_paying(exiled.last())
                        .if_(
                            !logic::Condition::CardType(LAND)
                                & mana_value().is(less_than(mana_value().of(THIS))),
                        )
                        .otherwise(nothing.clone()),
                ) & put(exiled.not_cast()).on_bottom_of(LIBRARY).in_random_order()
            })
    })
}

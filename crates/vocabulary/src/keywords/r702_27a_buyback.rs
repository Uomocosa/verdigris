use crate::prelude::*;

/// 702.27a
///
/// Buyback appears on some instants and sorceries. It represents two static abilities that
/// function while the spell is on the stack. “Buyback [cost]” means “You may pay an additional
/// [cost] as you cast this spell” and “If the buyback cost was paid, put this spell into its
/// owner’s hand instead of into that player’s graveyard as it resolves.” Paying a spell’s buyback
/// cost follows the rules for paying additional costs in rules 601.2b and 601.2f–h.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AdditionalCost`), like kicker (702.33a). The
/// second static ability is a stack replacement in the flashback shape (702.34a): if the
/// buyback cost was paid, the spell is put into its owner's hand instead of a graveyard as
/// it resolves (`DURING_RESOLUTION`), read back from the spell's paid marker by
/// `cost(ID).was_paid()`.
#[must_use]
pub fn buyback(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AdditionalCost::optional(ID, mana),
        |_additional_cost| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.27a/buyback");

fn abilities() -> Vec<terms::Modification> {
    // 702.27a: "If the buyback cost was paid, put this spell into its owner's hand instead of into
    // that player's graveyard as it resolves."
    modifications![
        if_(THIS)
            .would(leave(STACK) & put_into(GRAVEYARD) & DURING_RESOLUTION)
            .when(cost(ID).was_paid())
            .instead(put(THIS).into(HAND.of(OWNER)))
            .modification,
    ]
}

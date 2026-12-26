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
/// The cost is an ability of the spell (`additional_cost(ID).may(pay(mana))`), like kicker
/// (702.33a). The
/// second static ability is a stack replacement in the flashback shape (702.34a): if the
/// buyback cost was paid, the spell is put into its owner's hand instead of a graveyard as
/// it resolves (`DURING_RESOLUTION`), read back from the spell's paid marker by
/// `cost(ID).was_paid()`. With no zone stated the replacement functions from the battlefield
/// and the stack (113.6), so it is read from the spell on the stack.
#[keyword("702.27a/buyback")]
pub fn buyback(mana: logic::Cost) -> logic::Keyword {
    additional_cost(ID).may(pay(mana));
    // 702.27a: "If the buyback cost was paid, put this spell into its owner's hand instead of into
    // that player's graveyard as it resolves."
    if_(THIS)
        .would(leave(STACK) & put_into(GRAVEYARD) & DURING_RESOLUTION)
        .when(cost(ID).was_paid())
        .instead(put(THIS).into(HAND.of(OWNER)))
}

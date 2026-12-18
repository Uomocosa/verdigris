use crate::prelude::*;

/// 702.66a
///
/// Delve is a static ability that functions while the spell with delve is on the stack. “Delve”
/// means “For each generic mana in this spell’s total cost, you may exile a card from your
/// graveyard rather than pay that mana.”
///
/// # Restates
///
/// 702.66b The delve ability isn’t an additional or alternative cost and applies only after the
/// total cost of the spell with delve is determined.
///
/// 702.66c Multiple instances of delve on the same spell are redundant.
///
/// # Notes
///
/// Delve is not a cost reduction (702.66b): it is a payment option, read by the engine from this
/// keyword's presence on the spell while paying its total cost (601.2h), once 601.2f has locked
/// that total in. Each card exiled from the caster's graveyard pays one generic mana of the
/// locked-in total; colored mana must still be paid with mana.
#[must_use]
pub fn delve() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.66a/delve");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

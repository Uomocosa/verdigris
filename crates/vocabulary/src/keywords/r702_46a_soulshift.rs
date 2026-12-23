use crate::prelude::*;

/// 702.46a
///
/// Soulshift is a triggered ability. “Soulshift N” means “When this permanent is put into a
/// graveyard from the battlefield, you may return target Spirit card with mana value N or less from
/// your graveyard to your hand.”
///
/// # Restates
///
/// 702.46b If a permanent has multiple instances of soulshift, each triggers separately.
///
/// # Notes
///
/// 603.3d chooses a triggered ability's target as the ability goes on the stack, after state-based
/// actions (704.3). 704.5d: "If a token is in a zone other than the battlefield, it ceases to
/// exist." A token in a graveyard is therefore already gone when the target is chosen, so only a
/// card can be there and `card()` is implicit; it is left out because it has no Datalog translation
/// in the target-pick path. 400.3 sends a card to its owner's graveyard, so `GRAVEYARD.of(YOU)`
/// is the whole "from your graveyard" condition. 202.3e: X counts as 0 off the stack, which is
/// right for a card in a graveyard.
#[must_use]
pub fn soulshift(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n)).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.46/soulshift");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    modifications![when(THIS.provided(DIE), |_| {
        let spirit = target(
            1,
            subtype(SPIRIT) & in_zone(GRAVEYARD.of(YOU)) & mana_value().is(Value(*n).or_less()),
        );
        YOU.may(put(spirit).from(GRAVEYARD).into(HAND.of(YOU)))
    })]
}

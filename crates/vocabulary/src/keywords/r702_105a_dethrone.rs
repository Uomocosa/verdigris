use crate::prelude::*;

/// 702.105a Dethrone is a triggered ability. “Dethrone” means “Whenever this creature attacks the
/// player with the most life or tied for most life, put a +1/+1 counter on this creature.”
///
/// # Restates
///
/// 702.105b If a creature has multiple instances of dethrone, each triggers separately.
///
/// # Notes
///
/// Gatherer (Marchesa's Emissary): “Dethrone doesn't trigger if the creature attacks a
/// planeswalker, even if its controller has the most life. The same is true if the creature attacks
/// a battle, even if its protector has the most life.” The engine has no planeswalker/battle attack
/// declarations yet, so every `Attack` currently compares the defending player's life.
///
/// `ATTACKED_PLAYER` is the `Attack` event's `player` at every stage (508.1b, 508.3a): the attacked
/// player, resolved directly instead of through the attacker's `DefendingPlayerOf` marker. A
/// planeswalker/battle target and the Gatherer "doesn't trigger" ruling above remain unmodelled.
#[must_use]
pub fn dethrone() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).per_instance()
}

const ID: terms::KeywordId = terms::KeywordId("702.105/dethrone");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(
        THIS.provided(ATTACK & !life().is(greater_than(life().of(ATTACKED_PLAYER))).of(a(PLAYER))),
        |_| put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS),
    )]
}

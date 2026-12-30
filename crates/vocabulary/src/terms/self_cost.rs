/// 701.9a To discard a card, move it from its owner’s hand to that player’s graveyard.
///
/// # See also
///
/// 118.1. A cost is an action or payment necessary to take another action or to stop another action
/// from taking place. To pay a cost, a player carries out the instructions specified by the spell,
/// ability, or effect that contains that cost.
///
/// 113.6m An ability whose cost or effect specifies that it moves the object it’s on out of a
/// particular zone functions only in that zone, unless its trigger condition or a previous part of
/// its cost or effect specifies that the object is put into that zone or, if the object is an Aura,
/// that the object it enchants leaves the battlefield. The same is true if the effect of that
/// ability creates a delayed triggered ability whose effect moves the object out of a particular
/// zone.
///
/// # See also
///
/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SelfCost {
    Discard,
    /// The exile action paid as an activation cost (702.97a scavenge).
    Exile,
    /// 701.20a To reveal a card, show that card to all players for a brief time.
    /// 701.20b Revealing a card doesn’t cause it to leave the zone it’s in.
    Reveal,
    /// Sacrificing this permanent as an activation cost.
    Sacrifice,
}

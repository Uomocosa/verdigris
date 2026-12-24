use crate::prelude::*;

/// 702.154a
///
/// Enlist represents a static ability and a triggered ability. Enlist means “As this
/// creature attacks, you may tap up to one untapped creature you control that you didn’t choose
/// to attack with and that either has haste or has been under your control continuously since
/// this turn began. When you do, this creature gets +X/+0 until end of turn, where X is the
/// tapped creature’s power.”
///
/// # Restates
///
/// 702.154b Enlist’s static ability represents an optional cost to attack (see rule 508.1g).
/// Its triggered ability is linked to that static ability (see rule 607.2h).
///
/// 702.154c A creature “enlists” another creature when you pay the cost of the creature’s
/// enlist ability by tapping the other creature. Note that it isn’t possible for a creature to
/// enlist itself.
///
/// 702.154d Multiple instances of enlist on a single creature function independently. The
/// triggered ability represented by each instance of enlist triggers only once and only for
/// the cost associated with that enlist ability.
///
/// # Notes
///
/// This file is the keyword marker only, like spectacle’s data carrier: the static ability’s
/// optional cost (508.1g) and the linked triggered ability’s pump are performed by
/// `r508_1a_declare_attackers`, the rule that owns declaring attackers. The asks are written
/// with the declaration and answered while priority is suspended for the open choice, so the
/// pump lands before any player receives priority — but after the `Attack` attempts are
/// written, not locked in beforehand (508.1h), and after the attacker has become attacking.
/// Each enlist attacker’s candidate set is read at declaration time. 702.154d: each instance of
/// enlist on one creature asks on its own; the asks are not joined into one question unless they
/// offer nothing in common (see `r508_1a_declare_attackers`).
#[must_use]
pub fn enlist() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.154/enlist");

const fn abilities() -> Vec<terms::Modification> {
    Vec::new()
}

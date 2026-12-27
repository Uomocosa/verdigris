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
/// The static ability is the `Change::Hook` on `Attack` that `as_` writes: the declare
/// attackers cost step (`r508_1g`–`r508_1j`) collects it as the optional cost to attack
/// (508.1g, 702.154b), and pays it before the creature becomes attacking (508.1k). “When you
/// do” is the linked triggered ability (607.2h): `when_you_do` creates it as a reflexive
/// delayed triggered ability (603.12) when the cost is paid, so the +X/+0 goes on the stack
/// and resolves like any triggered ability, with X read from the tapped creature then. Each
/// instance of enlist carries its own hook and its own trigger (702.154d), and a trigger
/// created by one instance’s cost refers only to the creature tapped for that cost.
///
/// “Untapped creature you control” is written in the filter
/// (`creature() & controlled_by(YOU) & !tapped()`), as 702.154a says it; the candidate set
/// is read when the cost is asked
/// (508.1g) and re-read when it is paid, so a creature already tapped for another enlist
/// gives no bonus to this one (701.26a).
#[keyword("702.154/enlist")]
pub fn enlist() -> logic::Keyword {
    as_(
        THIS.provided(ATTACK),
        YOU.may(tap(up_to(
            1,
            creature()
                & controlled_by(YOU)
                & !tapped()
                & !chosen_to_attack()
                & (with(haste()) | under_your_control_since_turn_began()),
        )))
        .when_you_do(|enlisted| THIS.get(pt!(+power().of(enlisted), +0)).until_end_of_turn()),
    )
}

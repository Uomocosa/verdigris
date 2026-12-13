use crate::prelude::*;

/// 702.30a Echo is a triggered ability.
///
/// “Echo [cost]” means “At the beginning of your upkeep, if this permanent came under your control
/// since the beginning of your last upkeep, sacrifice it unless you pay [cost].”
///
/// # See also
///
/// Karmic Guide ruling (2021-06-18): "Your permanent's echo ability will trigger at the beginning
/// of your upkeep if it entered the battlefield since the beginning of your last upkeep, or if you
/// gained control of it since the beginning of your last upkeep."
///
/// Karmic Guide ruling (2021-06-18): "Paying for echo is always optional. When the echo triggered
/// ability resolves, if you can't pay the echo cost or choose not to, you sacrifice that
/// permanent."
///
/// # Notes
///
/// 603.4 intervening "if": checked at trigger time and at resolution. "Your last upkeep" while
/// your upkeep is going on is the previous one, keyed by turn number. `COME_UNDER_CONTROL` is
/// `ENTER | GainControl` (110.2 / 613.1b / 603.10d). The subject is `THIS` alone: at both 603.4
/// checks echo's `YOU` is `THIS`'s controller, so "controlled by you" would always be true, and
/// 702.30a's "came under your control" is satisfied by the permanent's current controller. A gain
/// to another player is harmless while a gain to you is also in the window; a future card that
/// needs the gainer pinned to a particular player would need a player argument constraint on the
/// `GainControl` branch.
///
/// # Errata
///
/// 702.30b Urza block cards with the echo ability were printed without an echo cost. These cards
/// have been given errata in the Oracle card reference; each one now has an echo cost equal to its
/// mana cost.
#[must_use]
pub fn echo(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(ID, cost, |cost| abilities(*cost))
}

const ID: terms::KeywordId = terms::KeywordId("702.30/echo");

fn abilities(cost: logic::Cost) -> Vec<terms::Modification> {
    modifications![at(
        beginning_of(UPKEEP).of(YOU).if_(
            happened(THIS.provided(COME_UNDER_CONTROL)).since_the_beginning_of_your_last(UPKEEP),
        ),
        |_| sacrifice_object(THIS).unless(YOU.pay(cost)),
    )]
}

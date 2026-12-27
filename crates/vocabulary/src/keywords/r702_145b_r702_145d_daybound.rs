use crate::prelude::*;

/// 702.145b
///
/// Daybound is found on the front faces of some double-faced cards and represents three
/// static abilities. “Daybound” means “If it is night and this permanent is represented by a
/// double-faced card, it enters transformed,” “As it becomes night, if this permanent is front
/// face up, transform it,” and “This permanent can’t transform except due to its daybound
/// ability.” See rule 730, “Day and Night.”
///
/// 702.145d Any time a player controls a permanent with daybound, if it’s neither day nor night,
/// it becomes day.
///
/// # See also
///
/// 702.145a Daybound and nightbound are found on opposite faces of some double-faced cards (see
/// rule 712, “Double-Faced Cards”).
///
/// # Notes
///
/// The “As it becomes night” sentence is the second ability below: a `Change::Hook` on
/// `BecomesNight` (730.1) held by this permanent, performed when the becoming happens in
/// the untap step, with [`DAYBOUND_CAUSE`] as the transform’s `cause` (`.due_to(..)`).
/// `r702_145c` still
/// announces the transform with `cause` [`DAYBOUND_CAUSE`] for the “any time” cases of
/// 702.145c (the permanent enters, gains daybound or changes controller while it is night),
/// and stands down for the one settle pass right after a `BecomesNight`, so only one
/// transform is ever announced; `r702_145d_daybound` announces `BecomesDay` while the game
/// has neither designation (702.145d). This file carries the “can’t transform except due to
/// its daybound ability” static ability (702.145b) — only that `cause` is excepted — and,
/// per 701.28f (“If a spell or ability states that a permanent
/// can’t transform, that permanent also can’t convert”), the matching convert ban. A permanent
/// that has lost daybound has neither ban. The third static ability, “If it is night and this
/// permanent is represented by a double-faced card, it enters transformed” (702.145b), is the
/// first modification below: a 614.1c `Modify` replacement on the move to the battlefield
/// that enters the card with its back face up (712.14a) while it is night, so the entering
/// permanent is its back face from the moment it enters and no transform happens (702.145c
/// then has nothing to do for it: its back face has no daybound). The convert ban has no
/// `except_due_to` exception: it is 701.28f (“If a spell or ability states that a permanent
/// can’t transform, that permanent also can’t convert”), and no rule announces a `Convert`
/// with [`DAYBOUND_CAUSE`]. Known difference: the replacement’s `when` is only “it is night”;
/// it does not check this clause of 702.145b, “this permanent is represented by a
/// double-faced card”. A non-double-faced object with daybound (no pool card reaches one:
/// `grep -rn "gain(daybound" crates/` finds none, and only Tavern Ruffian prints daybound)
/// entering at night would get `enters_face` back face up and `r400_6_move_to_zone` would
/// skip the move (712.14a, “that card stays in its current zone”) instead of entering with
/// its front face up as 702.145b’s failed condition requires. Fix: a condition that the
/// entering object is represented by a double-faced card, joined to the replacement’s `when`.
/// No game test covers the transform and convert bans above (“This permanent can’t transform
/// except due to its daybound ability”, 702.145b; the convert ban is 701.28f): no fixture
/// transforms or converts another permanent (`grep -rn "transform(" crates/vocabulary/src/`
/// finds only `transform(THIS)` in Ludevic's Test Subject). Needs a card that transforms or
/// converts another permanent.
#[keyword("702.145/daybound")]
pub fn daybound() -> logic::Keyword {
    enters_transformed().if_(day_night_is(terms::DayNight::Night));
    as_it_becomes(terms::DayNight::Night)
        .if_(THIS.is(FRONT_FACE_UP))
        .due_to(DAYBOUND_CAUSE)
        .do_(transform(THIS));
    THIS.cant_be(transformed()).except_due_to(DAYBOUND_CAUSE).per(CANT_TRANSFORM);
    THIS.cant_be(converted()).per(CANT_CONVERT)
}

pub const CANT_TRANSFORM: logic::RestrictionId =
    logic::RestrictionId::rule("702.145b/cant-transform");
pub const CANT_CONVERT: logic::RestrictionId = logic::RestrictionId::rule("702.145b/cant-convert");
pub const DAYBOUND_CAUSE: terms::EventId = terms::EventId("702.145c/daybound");

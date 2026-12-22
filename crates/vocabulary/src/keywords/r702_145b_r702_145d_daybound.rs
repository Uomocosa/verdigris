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
/// The transform parts are engine rules, not abilities here: `r702_145c_daybound` announces the
/// transform with `cause` [`DAYBOUND_CAUSE`] while it’s night (702.145c), and
/// `r702_145d_daybound` announces `BecomesDay` while the game has neither designation
/// (702.145d). This file carries the “can’t transform except due to its daybound ability”
/// static ability (702.145b) and, per 701.28f (“If a spell or ability states that a permanent
/// can’t transform, that permanent also can’t convert”), the matching convert ban. A permanent
/// that has lost daybound has neither ban. Not modelled yet: “If it is night and this permanent
/// is represented by a double-faced card, it enters transformed” (702.145b) — entering with a
/// face is a later job; a front face that enters at night is transformed by 702.145c in the
/// same settle instead, which differs from entering transformed where the back face’s own
/// “when this enters” abilities would see the entry.
#[must_use]
pub fn daybound() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.145/daybound");
pub const CANT_TRANSFORM: logic::RestrictionId =
    logic::RestrictionId::rule("702.145b/cant-transform");
pub const CANT_CONVERT: logic::RestrictionId = logic::RestrictionId::rule("702.145b/cant-convert");
pub const DAYBOUND_CAUSE: terms::EventId = terms::EventId("702.145c/daybound");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(transformed())
            .unless(&logic::Condition::CausedBy(DAYBOUND_CAUSE))
            .per(CANT_TRANSFORM),
        THIS.cant_be(converted()).per(CANT_CONVERT)
    ]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::CANT_CONVERT;
    use super::CANT_TRANSFORM;
    use super::DAYBOUND_CAUSE;
    use super::daybound;

    #[test]
    fn test_usage() {
        assert_eq!(daybound().id, terms::KeywordId("702.145/daybound"));
        assert_eq!(
            daybound().abilities(),
            vec![
                logic::EventRule::new::<events::Transform>(events::Transform::PERMANENT)
                    .forbid(!logic::Condition::CausedBy(DAYBOUND_CAUSE))
                    .citing(CANT_TRANSFORM),
                logic::EventRule::new::<events::Convert>(events::Convert::PERMANENT)
                    .forbid(logic::Condition::True)
                    .citing(CANT_CONVERT),
            ]
        );
    }
}

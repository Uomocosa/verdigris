use crate::prelude::*;

/// 702.145e
///
/// Nightbound is found on the back faces of some double-faced cards and represents two
/// static abilities. “Nightbound” means “As it becomes day, if this permanent is back face up,
/// transform it” and “This permanent can’t transform except due to its nightbound ability.”
///
/// 702.145g Any time a player controls a permanent with nightbound, if it’s neither day nor
/// night and there are no permanents with daybound on the battlefield, it becomes night.
///
/// # See also
///
/// 702.145a Daybound and nightbound are found on opposite faces of some double-faced cards (see
/// rule 712, “Double-Faced Cards”).
///
/// # Notes
///
/// The transform part is an engine rule, not an ability here: `r702_145f_nightbound` announces
/// the transform with `cause` [`NIGHTBOUND_CAUSE`] while it’s day (702.145f), and
/// `r702_145g_nightbound` announces `BecomesNight` while neither and no permanent has daybound
/// (702.145g). This file carries the “can’t transform except due to its nightbound ability”
/// static ability (702.145e) and, per 701.28f (“If a spell or ability states that a permanent
/// can’t transform, that permanent also can’t convert”), the matching convert ban. A permanent
/// that has lost nightbound has neither ban.
#[must_use]
pub fn nightbound() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.145/nightbound");
pub const CANT_TRANSFORM: logic::RestrictionId =
    logic::RestrictionId::rule("702.145e/cant-transform");
pub const CANT_CONVERT: logic::RestrictionId = logic::RestrictionId::rule("702.145e/cant-convert");
pub const NIGHTBOUND_CAUSE: terms::EventId = terms::EventId("702.145f/nightbound");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(transformed())
            .unless(&logic::Condition::CausedBy(NIGHTBOUND_CAUSE))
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
    use super::NIGHTBOUND_CAUSE;
    use super::nightbound;

    #[test]
    fn test_usage() {
        assert_eq!(nightbound().id, terms::KeywordId("702.145/nightbound"));
        assert_eq!(
            nightbound().abilities(),
            vec![
                logic::EventRule::new::<events::Transform>(events::Transform::PERMANENT)
                    .forbid(!logic::Condition::CausedBy(NIGHTBOUND_CAUSE))
                    .citing(CANT_TRANSFORM),
                logic::EventRule::new::<events::Convert>(events::Convert::PERMANENT)
                    .forbid(logic::Condition::True)
                    .citing(CANT_CONVERT),
            ]
        );
    }
}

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
/// that has lost daybound has neither ban. The third static ability, “If it is night and this
/// permanent is represented by a double-faced card, it enters transformed” (702.145b), is the
/// first modification below: a 614.1c `Modify` replacement on the move to the battlefield
/// that enters the card with its back face up (712.14a) while it is night, so the entering
/// permanent is its back face from the moment it enters and no transform happens (702.145c
/// then has nothing to do for it: its back face has no daybound).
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
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::MoveToZone>(),
            change: terms::Change::Modify {
                holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                when: zone_is(BATTLEFIELD).of(events::MoveToZone::TO)
                    & day_night_is(terms::DayNight::Night),
                modification: terms::EnteringModification::EntersFace(terms::Face::Back),
            },
        }),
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
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::MoveToZone>(),
                    change: terms::Change::Modify {
                        holder: terms::ArgRef::Arg(events::MoveToZone::OBJECT),
                        when: crate::card_text::zone_is(crate::BATTLEFIELD)
                            .of(events::MoveToZone::TO)
                            & crate::card_text::day_night_is(terms::DayNight::Night),
                        modification: terms::EnteringModification::EntersFace(terms::Face::Back),
                    },
                }),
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

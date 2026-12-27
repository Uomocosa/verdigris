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
/// The “As it becomes day” sentence is the first ability below: a `Change::Hook` on
/// `BecomesDay` (730.1) held by this permanent, performed when the becoming happens in the
/// untap step, with [`NIGHTBOUND_CAUSE`] as the transform’s `cause` (`.due_to(..)`).
/// `r702_145f_nightbound`
/// still announces the transform with `cause` [`NIGHTBOUND_CAUSE`] for the “any time” cases
/// of 702.145f (the permanent enters, gains nightbound or changes controller while it is
/// day), and stands down for the one settle pass right after a `BecomesDay`, so only one
/// transform is ever announced; `r702_145g_nightbound` announces `BecomesNight` while
/// neither and no permanent has daybound (702.145g). This file carries the “can’t transform
/// except due to its nightbound ability” static ability (702.145e) — only that `cause` is
/// excepted — and, per 701.28f (“If a spell or ability
/// states that a permanent can’t transform, that permanent also can’t convert”), the
/// matching convert ban. A permanent that has lost nightbound has neither ban.
#[keyword("702.145/nightbound")]
pub fn nightbound() -> logic::Keyword {
    as_it_becomes(terms::DayNight::Day)
        .if_(THIS.is(BACK_FACE_UP))
        .due_to(NIGHTBOUND_CAUSE)
        .do_(transform(THIS));
    THIS.cant_be(transformed()).except_due_to(NIGHTBOUND_CAUSE).per(CANT_TRANSFORM);
    THIS.cant_be(converted()).per(CANT_CONVERT)
}

pub const CANT_TRANSFORM: logic::RestrictionId =
    logic::RestrictionId::rule("702.145e/cant-transform");
pub const CANT_CONVERT: logic::RestrictionId = logic::RestrictionId::rule("702.145e/cant-convert");
pub const NIGHTBOUND_CAUSE: terms::EventId = terms::EventId("702.145f/nightbound");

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
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::BecomesDay>(),
                    change: terms::Change::Hook {
                        holder: terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY,),
                        when: crate::card_text::BACK_FACE_UP,
                        then: terms::Then::Effects(vec![crate::card_text::transform(crate::THIS),]),
                        cause: NIGHTBOUND_CAUSE,
                    },
                }),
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

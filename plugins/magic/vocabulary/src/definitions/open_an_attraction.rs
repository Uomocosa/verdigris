use crate::prelude::*;

/// 701.51c
///
/// An ability which triggers whenever a player opens an Attraction triggers when that
/// player puts an Attraction card onto the battlefield while performing the instruction in
/// the above rule. If an effect prevents that Attraction from entering the battlefield or
/// replaces entering the battlefield with another event, that ability doesn’t trigger.
///
/// Opening is the `MoveToZone` onto the battlefield caused by `OpenAttraction` (701.51b), so
/// a prevented or replaced entering never matches: there is no such move.
#[definition("701.51c/open-an-attraction")]
pub fn open_an_attraction() -> Definition<events::MoveToZone> {
    let opened_onto_the_battlefield = events::MoveToZone::happens()
        .with_subject(events::MoveToZone::NEW_OBJECT)
        & logic::Condition::CausedBy(events::OpenAttraction::ID);
    let attraction_on_the_battlefield = zone_is(BATTLEFIELD).of(events::MoveToZone::TO)
        & subtype(ATTRACTION).of(events::MoveToZone::OBJECT);
    opened_onto_the_battlefield & attraction_on_the_battlefield
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic::event::Event;
    use crate::terms;

    use super::OPEN_AN_ATTRACTION;

    #[test]
    fn test_usage() {
        assert_eq!(
            OPEN_AN_ATTRACTION.events(),
            [(
                events::MoveToZone::ID,
                terms::ArgRef::NewObjectIn {
                    object: events::MoveToZone::OBJECT,
                    zone: events::MoveToZone::TO,
                },
            )]
        );
    }
}

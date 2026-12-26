use crate::logic;
use crate::terms;

/// What a "can't" static ability forbids: one event role, or a restriction verb.
pub trait CantSubject<E: logic::event::Event> {
    /// The event role the restriction is keyed on, and the condition it requires.
    fn into_cant(self) -> (terms::ArgRef, logic::Condition);
}

impl<E: logic::event::Event> CantSubject<E> for terms::ArgId {
    fn into_cant(self) -> (terms::ArgRef, logic::Condition) {
        (terms::ArgRef::Arg(self), !logic::Condition::True)
    }
}

impl<E: logic::event::Event> CantSubject<E> for terms::ArgRef {
    fn into_cant(self) -> (terms::ArgRef, logic::Condition) {
        (self, !logic::Condition::True)
    }
}

impl<E: logic::event::Event> CantSubject<E> for logic::CantRestriction<E> {
    fn into_cant(self) -> (terms::ArgRef, logic::Condition) {
        (terms::ArgRef::Arg(self.subject), !self.condition)
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::CantSubject;

    #[test]
    fn test_usage() {
        let (holder, requirement) =
            CantSubject::<events::MoveToZone>::into_cant(events::MoveToZone::TO);
        assert_eq!(holder, terms::ArgRef::Arg(events::MoveToZone::TO));
        assert_eq!(requirement, !logic::Condition::True);
        let restriction = logic::CantRestriction::<events::MoveToZone>::from_roles(
            events::MoveToZone::OBJECT,
            events::MoveToZone::TO,
        )
        .as_long_as(&card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO));
        let (subject, requirement) = CantSubject::<events::MoveToZone>::into_cant(restriction);
        assert_eq!(subject, terms::ArgRef::Arg(events::MoveToZone::OBJECT));
        assert_eq!(
            requirement,
            !card_text::zone_is(BATTLEFIELD).of(events::MoveToZone::TO)
        );
    }
}

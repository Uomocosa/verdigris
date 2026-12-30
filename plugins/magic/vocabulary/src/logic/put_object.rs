use crate::events;
use crate::logic;
use crate::terms;
use derive_more::From;

/// The object a `put` effect moves: a target to choose, or a role of the event being resolved.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From)]
pub enum PutObject {
    /// `put(target(1, creature()))`
    Target(logic::Target),
    /// `put(died)`
    Arg(terms::ArgRef),
    /// `put(one(creature()))`: a number chosen from a filter as the effect resolves
    /// (608.2d), or while a cost is paid. The choice is not a target (115.1d).
    Selection(terms::Selection),
}

impl From<terms::This> for PutObject {
    fn from(_: terms::This) -> Self {
        Self::Arg(terms::ArgRef::from(terms::This))
    }
}

impl From<logic::Created> for PutObject {
    fn from(created: logic::Created) -> Self {
        Self::Arg(terms::ArgRef::from(created))
    }
}

impl From<logic::Found> for PutObject {
    fn from(found: logic::Found) -> Self {
        Self::Arg(found.objects())
    }
}

impl From<events::MoveToZoneRoles> for PutObject {
    fn from(roles: events::MoveToZoneRoles) -> Self {
        Self::Arg(terms::ArgRef::from(roles))
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::logic;

    use super::PutObject;

    #[test]
    fn test_usage() {
        let object = PutObject::from(card_text::target(1, creature()));
        assert_eq!(
            object,
            PutObject::Target(logic::Target {
                min: 1,
                count: 1,
                filter: creature(),
                when: None,
            })
        );
    }
}

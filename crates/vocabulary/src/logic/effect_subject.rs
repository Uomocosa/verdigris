use crate::THIS;
use crate::events;
use crate::logic;
use crate::terms;

/// What an effect names: a chosen target (`target(..)`) or an object a reference already names
/// (`THIS`, `it`, an event role). Only the first is a target (115.1d); the second fills `object`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffectSubject {
    Target(logic::Target),
    Object(terms::ArgRef),
}

#[rustfmt::skip]
impl EffectSubject {
    #[must_use]
    pub(crate) fn is_this(&self) -> bool { *self == Self::from(THIS) }
}

impl From<logic::Target> for EffectSubject {
    fn from(target: logic::Target) -> Self {
        Self::Target(target)
    }
}

impl From<terms::ArgRef> for EffectSubject {
    fn from(reference: terms::ArgRef) -> Self {
        Self::Object(reference)
    }
}

impl From<terms::This> for EffectSubject {
    fn from(_: terms::This) -> Self {
        Self::Object(terms::ArgRef::from(terms::This))
    }
}

impl From<logic::Created> for EffectSubject {
    fn from(created: logic::Created) -> Self {
        Self::Object(terms::ArgRef::from(created))
    }
}

impl From<events::MoveToZoneRoles> for EffectSubject {
    fn from(roles: events::MoveToZoneRoles) -> Self {
        Self::Object(terms::ArgRef::from(roles))
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::logic;
    use crate::terms;

    use super::EffectSubject;

    #[test]
    fn test_usage() {
        assert_eq!(
            EffectSubject::from(card_text::target(1, creature())),
            EffectSubject::Target(logic::Target {
                min: 1,
                count: 1,
                filter: creature(),
                when: None,
            })
        );
        assert_eq!(
            EffectSubject::from(crate::THIS),
            EffectSubject::Object(terms::ArgRef::from(crate::THIS))
        );
    }
}

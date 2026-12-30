use crate::THIS;
use crate::events;
use crate::logic;
use crate::terms;

/// What an effect names: a chosen target (`target(..)`), an object a reference already names
/// (`THIS`, `it`, an event role), or a group (`all(..)` / `each(..)`).
///
/// Only the first is a target (115.1d); the second fills `object`. A group is no target
/// either: the verb acts on every matching object (608.2f).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EffectSubject {
    Target(logic::Target),
    Object(terms::ArgRef),
    Group(logic::Filter),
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

impl From<logic::ObjectsGroup> for EffectSubject {
    fn from(group: logic::ObjectsGroup) -> Self {
        Self::Group((*group).clone())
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
        let all_destroyed = card_text::destroy(card_text::all(creature()));
        let each_destroyed = card_text::destroy(card_text::each(creature()));
        assert_eq!(all_destroyed, each_destroyed);
        assert!(matches!(
            all_destroyed.kind,
            terms::EffectKind::Each(_, inner) if matches!(*inner, terms::EffectKind::Destroy)
        ));
        assert_eq!(
            EffectSubject::from(card_text::all(creature())),
            EffectSubject::Group(creature())
        );
        assert_eq!(
            EffectSubject::from(card_text::each(creature())),
            EffectSubject::Group(creature())
        );
    }
}

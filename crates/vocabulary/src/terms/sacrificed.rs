use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// What a sacrifice effect names: one object, or a number chosen from a filter.
pub enum Sacrificed {
    These(logic::EffectSubject),
    Chosen(terms::Selection),
}

impl From<terms::This> for Sacrificed {
    fn from(this: terms::This) -> Self {
        Self::These(logic::EffectSubject::from(this))
    }
}

impl From<terms::ArgRef> for Sacrificed {
    fn from(reference: terms::ArgRef) -> Self {
        Self::These(logic::EffectSubject::from(reference))
    }
}

impl From<logic::Created> for Sacrificed {
    fn from(created: logic::Created) -> Self {
        Self::These(logic::EffectSubject::from(created))
    }
}

impl From<terms::Selection> for Sacrificed {
    fn from(selection: terms::Selection) -> Self {
        Self::Chosen(selection)
    }
}

impl From<Sacrificed> for logic::Effect {
    fn from(sacrificed: Sacrificed) -> Self {
        match sacrificed {
            Sacrificed::These(logic::EffectSubject::Object(terms::ArgRef::Created)) => {
                Self::from_kind(terms::EffectKind::SacrificeObjects(terms::ArgRef::Created))
            }
            Sacrificed::These(subject) => {
                Self::for_subject(terms::EffectKind::SacrificeObject, subject)
            }
            Sacrificed::Chosen(terms::Selection { count, filter, .. }) => {
                Self::from_kind(terms::EffectKind::Sacrifice { count, filter })
            }
        }
    }
}

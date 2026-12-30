use crate::card_text;
use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// What an exile effect names: one object a reference or a target names, or a number chosen from
/// a filter as the effect resolves (608.2d).
pub enum Exiled {
    These(logic::EffectSubject),
    Chosen(terms::Selection),
    /// Craft's materials (702.167a): exiled from among permanents the activator
    /// controls and/or cards in the activator's graveyard. As an effect this does
    /// nothing; the materials are exiled only when the cost is paid.
    Materials(terms::ExileMaterials),
}

impl<T: Into<logic::EffectSubject>> From<T> for Exiled {
    fn from(subject: T) -> Self {
        Self::These(subject.into())
    }
}

impl From<terms::ExileMaterials> for Exiled {
    fn from(materials: terms::ExileMaterials) -> Self {
        Self::Materials(materials)
    }
}

impl From<terms::Selection> for Exiled {
    fn from(selection: terms::Selection) -> Self {
        Self::Chosen(selection)
    }
}

impl From<Exiled> for logic::Effect {
    fn from(exiled: Exiled) -> Self {
        match exiled {
            Exiled::These(logic::EffectSubject::Object(terms::ArgRef::Created)) => {
                Self::from_kind(terms::EffectKind::ExileObjects(terms::ArgRef::Created))
            }
            Exiled::These(subject) => Self::for_subject(terms::EffectKind::Exile, subject),
            Exiled::Chosen(terms::Selection { count, filter, .. }) => {
                card_text::choose(count, filter).then(|chosen| {
                    Self::for_subject(terms::EffectKind::Exile, chosen.object().into())
                })
            }
            Exiled::Materials(_) => Self::from_kind(terms::EffectKind::Nothing),
        }
    }
}

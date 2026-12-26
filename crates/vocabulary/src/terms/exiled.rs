use crate::card_text;
use crate::logic;
use crate::terms;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
/// What an exile effect names: one object a reference or a target names, or a number chosen from
/// a filter as the effect resolves (608.2d).
pub enum Exiled {
    These(logic::EffectSubject),
    Chosen(terms::Selection),
}

impl<T: Into<logic::EffectSubject>> From<T> for Exiled {
    fn from(subject: T) -> Self {
        Self::These(subject.into())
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
            Exiled::These(subject) => Self::for_subject(terms::EffectKind::Exile, subject),
            Exiled::Chosen(terms::Selection { count, filter, .. }) => {
                card_text::choose(count, filter).then(|chosen| {
                    Self::for_subject(terms::EffectKind::Exile, chosen.object().into())
                })
            }
        }
    }
}

use crate::logic;
use crate::terms;

/// What `tap(..)` names: a number chosen from a filter (a cost, or a choice as the effect
/// resolves), or a group (`all(..)` / `each(..)`) whose every matching object is tapped.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TapSubject {
    Chosen(terms::Selection),
    Group(logic::Filter),
}

impl From<terms::Selection> for TapSubject {
    fn from(selection: terms::Selection) -> Self {
        Self::Chosen(selection)
    }
}

impl From<terms::This> for TapSubject {
    fn from(this: terms::This) -> Self {
        Self::Chosen(terms::Selection::from(this))
    }
}

impl From<logic::ObjectsGroup> for TapSubject {
    fn from(group: logic::ObjectsGroup) -> Self {
        Self::Group((*group).clone())
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;

    use super::TapSubject;

    #[test]
    fn test_usage() {
        assert_eq!(
            TapSubject::from(card_text::one(creature())),
            TapSubject::Chosen(card_text::one(creature()))
        );
        assert_eq!(
            TapSubject::from(card_text::all(creature())),
            TapSubject::Group(creature())
        );
        assert_eq!(
            TapSubject::from(card_text::each(creature())),
            TapSubject::Group(creature())
        );
    }
}

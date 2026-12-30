use crate::logic;
use crate::terms;

/// What `tap(..)` names: a number chosen from a filter (a cost, or a choice as the effect
/// resolves), or a group (`all(..)` / `each(..)`) whose every matching object is tapped.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TapSubject {
    Chosen(terms::Selection),
    Group(logic::Each),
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

impl From<terms::All> for TapSubject {
    fn from(all: terms::All) -> Self {
        Self::Group(logic::Each::Objects((*all).clone()))
    }
}

impl From<logic::Each> for TapSubject {
    fn from(each: logic::Each) -> Self {
        Self::Group(each)
    }
}

#[cfg(test)]
mod tests {
    use crate::OPPONENT;
    use crate::card_text;
    use crate::creature;
    use crate::logic;

    use super::TapSubject;

    #[test]
    fn test_usage() {
        assert_eq!(
            TapSubject::from(card_text::one(creature())),
            TapSubject::Chosen(card_text::one(creature()))
        );
        assert_eq!(
            TapSubject::from(card_text::all(creature())),
            TapSubject::Group(logic::Each::Objects(creature()))
        );
        assert_eq!(
            TapSubject::from(card_text::each(OPPONENT)),
            TapSubject::Group(logic::Each::Players(logic::Players::Opponents))
        );
    }
}

use crate::terms;

/// The events that follow an effect in card text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Then {
    Events(Vec<terms::EventTemplate>),
    May(terms::EventTemplate),
}

impl From<Vec<terms::EventTemplate>> for Then {
    fn from(then: Vec<terms::EventTemplate>) -> Self {
        Self::Events(then)
    }
}

impl From<terms::EventTemplate> for Then {
    fn from(then: terms::EventTemplate) -> Self {
        Self::Events(vec![then])
    }
}

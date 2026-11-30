use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Then {
    Events(Vec<rules::EventTemplate>),
    May(rules::EventTemplate),
}

impl From<Vec<rules::EventTemplate>> for Then {
    fn from(then: Vec<rules::EventTemplate>) -> Self {
        Self::Events(then)
    }
}

impl From<rules::EventTemplate> for Then {
    fn from(then: rules::EventTemplate) -> Self {
        Self::Events(vec![then])
    }
}

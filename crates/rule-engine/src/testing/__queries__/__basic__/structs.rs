use crate::rules;
use crate::testing;

pub struct Sample {
    pub event: testing::EventKind,
    pub condition: rules::Condition,
    pub known_gap: Option<&'static str>,
}

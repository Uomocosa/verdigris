use bevy::ecs::system::SystemParam;
use bevy::prelude::Query;
use frogmyr::Facts;
use frogmyr::Rel;

use crate::datalog;
use crate::players;
use crate::rules;

#[derive(SystemParam, Clone, Copy)]
pub struct Answers<'w, 's> {
    pub rules: rules::Rules<'w, 's>,
    pub rulesets: Query<'w, 's, &'static datalog::Ruleset>,
}

pub struct FactProjector {
    pub name: &'static str,
    pub produces: &'static [Rel],
    pub run: fn(
        &datalog::Answers,
        players::PlayerId,
        &mut Facts,
        &rules::ModificationsCache<'_, '_, '_>,
    ),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledCardRules {
    pub(crate) event: &'static str,
    pub(crate) rules: Vec<frogmyr::Rule>,
    pub(crate) holds_used: usize,
    pub(crate) inputs: Vec<(rules::Target, rules::Change)>,
}

use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Rel;

use crate::players;
use crate::rules;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TriggerMatch {
    pub source: Entity,
    pub ability_ordinal: usize,
    pub holder: Entity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TriggerBinding {
    pub subject_var: &'static str,
    pub is_definition_waived: bool,
}

pub struct FactProjector {
    pub name: &'static str,
    pub produces: &'static [Rel],
    pub run: fn(&rules::Rules, players::PlayerId, &mut Facts),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledCardRules {
    pub(crate) event: &'static str,
    pub(crate) rules: Vec<frogmyr::Rule>,
    pub(crate) holds_used: usize,
    pub(crate) inputs: Vec<(rules::Target, rules::Change)>,
}

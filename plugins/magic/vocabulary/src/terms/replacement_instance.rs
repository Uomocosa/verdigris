use crate::terms;
use bevy::prelude::Entity;

/// 614.1.
///
/// Some continuous effects are replacement effects. Like prevention effects (see rule 615),
/// replacement effects apply continuously as events happen—they aren’t locked in ahead of time.
/// Such effects watch for a particular event that would happen and completely or partially replace
/// that event with a different event. They act like “shields” around whatever they’re affecting.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReplacementInstance {
    pub source: Entity,
    pub change: terms::RuleChange,
    /// 607.2b: the linked pair of the replacement ability that made this change, if it is in
    /// one. An exile it performs records this pair (`ExileLink`).
    pub pair: Option<terms::LinkPair>,
}

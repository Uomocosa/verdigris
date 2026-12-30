use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 302.6.
///
/// A creature’s activated ability with the tap symbol or the untap symbol in its activation cost
/// can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct SummoningSick;

impl logic::ComponentIdentity for SummoningSick {
    const ID: terms::ComponentId = terms::ComponentId("summoning_sick");
}

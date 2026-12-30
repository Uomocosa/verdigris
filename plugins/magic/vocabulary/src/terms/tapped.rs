use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 110.5.
///
/// A permanent’s status is its physical state. There are four status categories, each of which has
/// two possible values: tapped/untapped, flipped/unflipped, face up/face down, and phased in/phased
/// out. Each permanent always has one of these values for each of these categories.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tapped;

impl logic::ComponentIdentity for Tapped {
    const ID: terms::ComponentId = terms::ComponentId("tapped");
}

use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 702.26g
///
/// When a permanent phases out, any Auras, Equipment, or Fortifications attached to that permanent
/// phase out at the same time. This alternate way of phasing out is known as phasing out
/// “indirectly.” An Aura, Equipment, or Fortification that phased out indirectly won’t phase in by
/// itself, but instead phases in along with the permanent it’s attached to.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhasedOutIndirectly;

impl logic::ComponentIdentity for PhasedOutIndirectly {
    const ID: terms::ComponentId = terms::ComponentId("phased_out_indirectly");
}

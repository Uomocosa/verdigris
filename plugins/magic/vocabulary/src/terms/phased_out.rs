use crate::logic;
use crate::terms;
use bevy::prelude::Component;
use derive_more::Deref;

/// 110.5.
///
/// A permanent’s status is its physical state. There are four status categories, each of which has
/// two possible values: tapped/untapped, flipped/unflipped, face up/face down, and phased in/phased
/// out. Each permanent always has one of these values for each of these categories.
///
/// # See also
///
/// 502.1. First, all phased-in permanents with phasing that the active player controls phase out,
/// and all phased-out permanents that the active player controlled when they phased out phase in.
/// This all happens simultaneously. This turn-based action doesn’t use the stack. See rule 702.26,
/// “Phasing.”
///
/// # Notes
///
/// The player recorded here is the permanent’s controller at the moment it phased out: a
/// control-changing effect can end while the permanent is phased out, so the current controller
/// is not always the player whose untap step phases it back in.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct PhasedOut(pub terms::PlayerId);

impl logic::ComponentIdentity for PhasedOut {
    const ID: terms::ComponentId = terms::ComponentId("phased_out");
}

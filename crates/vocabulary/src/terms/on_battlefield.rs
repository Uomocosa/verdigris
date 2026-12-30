use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 110.1.
///
/// A permanent is a card or token on the battlefield. A permanent remains on the battlefield
/// indefinitely. A card or token becomes a permanent as it enters the battlefield and it stops
/// being a permanent as it’s moved to another zone by an effect or rule.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnBattlefield;

impl logic::ComponentIdentity for OnBattlefield {
    const ID: terms::ComponentId = terms::ComponentId("on_battlefield");
}

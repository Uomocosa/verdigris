use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 110.4.
///
/// There are six permanent types: artifact, battle, creature, enchantment, land, and planeswalker.
/// Instant and sorcery cards can’t enter the battlefield and thus can’t be permanents. Some kindred
/// cards can enter the battlefield and some can’t, depending on their other card types. See section
/// 3, “Card Types.”
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Creature;

impl logic::ComponentIdentity for Creature {
    const ID: terms::ComponentId = terms::ComponentId("creature");
}

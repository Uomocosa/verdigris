use crate::logic;
use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

/// 702.5a
///
/// Enchant is a static ability, written “Enchant [object or player].” The enchant ability restricts
/// what an Aura spell can target and what an Aura can enchant.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Enchanting(pub Entity);

#[rustfmt::skip]
impl logic::entity_component::EntityComponent for Enchanting {
    const ID: terms::ComponentId = terms::ComponentId("enchanting");
    fn targets(&self) -> Vec<Entity> { vec![**self] }
}

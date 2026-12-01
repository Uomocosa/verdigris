use crate::logic;
use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Owner(pub terms::PlayerId);

#[rustfmt::skip]
impl logic::entity_component::EntityComponent for Owner {
    fn targets(&self) -> Vec<Entity> { vec![***self] }
}

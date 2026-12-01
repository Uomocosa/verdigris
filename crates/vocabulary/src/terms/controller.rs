use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

use crate::rules;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Controller(pub terms::PlayerId);

#[rustfmt::skip]
impl rules::traits::entity_component::EntityComponent for Controller {
    fn targets(&self) -> Vec<Entity> { vec![***self] }
}

use crate::logic;
use crate::terms;
use bevy::prelude::{Component, Entity};
use derive_more::Deref;

/// 110.2.
///
/// A permanent’s owner is the same as the owner of the card that represents it (unless it’s a
/// token; see rule 111.2). A permanent’s controller is, by default, the player under whose control
/// it entered the battlefield. Every permanent has a controller.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Controller(pub terms::PlayerId);

#[rustfmt::skip]
impl logic::entity_component::EntityComponent for Controller {
    const ID: terms::ComponentId = terms::ComponentId("controller");
    fn targets(&self) -> Vec<Entity> { vec![***self] }
}

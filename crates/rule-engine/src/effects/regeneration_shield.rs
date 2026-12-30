use bevy::prelude::Component;
use derive_more::Deref;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct RegenerationShield(pub u32);

impl logic::ComponentIdentity for RegenerationShield {
    const ID: terms::ComponentId = terms::ComponentId("regeneration_shield");
}

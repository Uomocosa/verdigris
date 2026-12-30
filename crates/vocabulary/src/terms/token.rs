use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 111.1.
///
/// Some effects put tokens onto the battlefield. A token is a marker used to represent any
/// permanent that isn’t represented by a card.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token;

impl logic::ComponentIdentity for Token {
    const ID: terms::ComponentId = terms::ComponentId("token");
}

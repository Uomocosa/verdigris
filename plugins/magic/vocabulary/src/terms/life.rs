use bevy::prelude::Component;
use derive_more::Deref;

use crate::logic;
use crate::terms;

/// A player's current life total.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deref)]
pub struct Life(pub i32);

impl logic::ComponentIdentity for Life {
    const ID: terms::ComponentId = terms::ComponentId("life");
}

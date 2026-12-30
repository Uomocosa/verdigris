use bevy::prelude::Component;
use derive_more::Deref;

/// 903.8.
///
/// A player may cast a commander they own from the command zone. A commander cast from the
/// command zone costs an additional {2} for each previous time the player casting it has cast it
/// from the command zone that game. This additional cost is informally known as the “commander
/// tax.”
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct CommanderCastsFromCommandZone(pub u32);

// no test_usage necessary

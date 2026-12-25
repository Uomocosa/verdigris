use bevy::prelude::Entity;
use vocabulary_macros::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 702.82b
///
/// Some objects have abilities that refer to the number of creatures the permanent devoured.
/// “It devoured” means “sacrificed as a result of its devour ability as it entered the
/// battlefield.”
///
/// The object is the permanent that entered; `count` is the number of creatures sacrificed
/// as the choice of its devour ability was made (702.82a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Devour {
    #[arg]
    pub object: Entity,
    pub count: u32,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for Devour {
    const ID: terms::EventId = terms::EventId("702.82b/devour");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

use crate::logic::event::Event;
use crate::terms;

/// 702.112b
///
/// Renowned is a designation that has no rules meaning other than to act as a marker that
/// the renown ability and other spells and abilities can identify. Only permanents can be or become
/// renowned. Once a permanent becomes renowned, it stays renowned until it leaves the battlefield.
/// Renowned is neither an ability nor part of the permanent’s copiable values.
///
/// # Notes
///
/// The object is a permanent for 702.112b, but a player for the city's blessing
/// (702.131c): designations are held per object, player entities included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct BecomeDesignation {
    #[arg]
    pub object: Entity,
    pub designation: terms::Designation,
    #[arg]
    pub cause: terms::EventId,
}

impl Event for BecomeDesignation {
    const ID: terms::EventId = terms::EventId("702.112b/become-designation");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::OBJECT);
}

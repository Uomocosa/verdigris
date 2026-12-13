use crate::logic;
use crate::logic::event::Event;
use crate::terms;

use bevy::prelude::Entity;
use verdigris_event_derive::EventArgs;

pub use crate::events::sacrifice_request::SacrificeRequest;

/// Choice id for choosing a permanent to sacrifice (CR 701.21a).
pub const SACRIFICE: terms::ChoiceId = terms::ChoiceId("701.21a/sacrifice");
/// Restriction: the chosen object is not a permanent (CR 701.21a).
pub const NOT_A_PERMANENT: logic::RestrictionId = logic::RestrictionId::rule("701.21a/permanent");

/// The CR 701.21a sacrifice game action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EventArgs)]
pub struct Sacrifice {
    #[arg]
    pub permanent: Entity,
    #[arg]
    pub cause: terms::EventId,
    #[arg]
    pub player: terms::PlayerId,
    /// 113.7. The source of the ability whose resolution performs the sacrifice (702.110b).
    #[arg]
    pub source: Entity,
}

impl Event for Sacrifice {
    const ID: terms::EventId = terms::EventId("701.21a/sacrifice");
    const HOLDER: terms::ArgRef = terms::ArgRef::Arg(Self::PERMANENT);
}

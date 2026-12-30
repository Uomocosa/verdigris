use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 903.3.
///
/// Each deck has a legendary card designated as its commander. That card must be either (a)
/// a creature card, (b) a Vehicle card, or (c) a Spacecraft card with one or more power/toughness
/// boxes. This designation is not a characteristic of the object represented by the card; rather,
/// it is an attribute of the card itself. The card retains this designation even when it changes
/// zones.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Commander;

impl logic::ComponentIdentity for Commander {
    const ID: terms::ComponentId = terms::ComponentId("commander");
}

// no test_usage necessary

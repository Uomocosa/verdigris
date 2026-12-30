use bevy::prelude::Component;

/// 702.2c
///
/// Any nonzero amount of combat damage assigned to a creature by a source with deathtouch is
/// considered to be lethal damage for the purposes of determining if a proposed combat damage
/// assignment is valid, regardless of that creature’s toughness. See rules 510.1c–d.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DealtByDeathtouch;

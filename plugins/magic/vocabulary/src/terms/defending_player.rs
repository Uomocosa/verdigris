use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 508.5.
///
/// If an ability of an attacking creature refers to a defending player, or a spell or ability
/// refers to both an attacking creature and a defending player, then unless otherwise specified,
/// the defending player it’s referring to is the player that creature is attacking, the controller
/// of the planeswalker that creature is attacking, or the protector of the battle that creature is
/// attacking. If that creature is no longer attacking, the defending player it’s referring to is
/// the player that creature was attacking before it was removed from combat, the controller of the
/// planeswalker that creature was attacking before it was removed from combat, or the protector of
/// the battle that creature was attacking before it was removed from combat.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefendingPlayer;

impl logic::ComponentIdentity for DefendingPlayer {
    const ID: terms::ComponentId = terms::ComponentId("defending_player");
}

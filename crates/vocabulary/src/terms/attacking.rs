use bevy::prelude::Component;
use derive_more::Deref;

use crate::terms;

/// 508.1.
///
/// First, the active player declares attackers. This turn-based action doesn’t use the stack. To
/// declare attackers, the active player follows the steps below, in order. If at any point during
/// the declaration of attackers, the active player is unable to comply with any of the steps listed
/// below, the declaration is illegal; the game returns to the moment before the declaration (see
/// rule 732, “Handling Illegal Actions”).
///
/// # See also
///
/// 508.1b If the defending player controls any planeswalkers, is the protector of any battles, or
/// the game allows the active player to attack multiple other players, the active player announces
/// which player, planeswalker, or battle each of the chosen creatures is attacking.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Attacking(pub terms::PlayerId);

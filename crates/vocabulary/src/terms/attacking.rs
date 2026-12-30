use crate::logic;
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
///
/// # Notes
///
/// 508.4. If a creature is put onto the battlefield attacking, its controller chooses which
/// defending player, planeswalker a defending player controls, or battle a defending player
/// protects it’s attacking as it enters the battlefield (unless the effect that put it onto the
/// battlefield specifies what it’s attacking). Similarly, if an effect states that a creature is
/// attacking, its controller chooses which defending player, planeswalker a defending player
/// controls, or battle a defending player protects it’s attacking (unless the effect has already
/// specified). Such creatures are “attacking” but, for the purposes of trigger events and effects,
/// they never “attacked.”
///
/// The inner `PlayerId` is the player being attacked (508.1b, 508.4), not the creature's
/// controller: `r508_1k` writes it from `Did<Attack>` and `write.rs` writes it from
/// `BecomeAttacking.player`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Deref)]
pub struct Attacking(pub terms::PlayerId);

impl logic::ComponentIdentity for Attacking {
    const ID: terms::ComponentId = terms::ComponentId("attacking");
}

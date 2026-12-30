use crate::logic;
use crate::terms;
use bevy::prelude::Component;

/// 508.1a
///
/// The active player chooses which creatures that they control, if any, will attack. The
/// chosen creatures must be untapped, they can’t also be battles, and each one must either have
/// haste or have been controlled by the active player continuously since the turn began.
///
/// # Notes
///
/// Written by `r508_1a_declare_attackers` for each creature chosen in a declaration and
/// removed by `r508_1k_becomes_attacking` when the creature becomes attacking, so it holds
/// only between choosing attackers (508.1a) and becoming attacking (508.1k): the window in
/// which optional attack costs are chosen and paid (508.1g-j). A creature put onto the
/// battlefield attacking (508.4) never receives it, because it was never chosen (508.1a).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChosenToAttack;

impl logic::ComponentIdentity for ChosenToAttack {
    const ID: terms::ComponentId = terms::ComponentId("chosen_to_attack");
}

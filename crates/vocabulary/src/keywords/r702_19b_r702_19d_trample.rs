use crate::prelude::*;

/// 702.19b
///
/// The controller of an attacking creature with trample first assigns damage to the creature(s)
/// blocking it. Once all those blocking creatures are assigned lethal damage, any excess damage is
/// assigned as its controller chooses among those blocking creatures and the player, planeswalker,
/// or battle the creature is attacking. When checking for assigned lethal damage, take into account
/// damage already marked on the creature and damage from other creatures that’s being assigned
/// during the same combat damage step, but not any abilities or effects that might change the
/// amount of damage that’s actually dealt. The attacking creature’s controller need not assign
/// lethal damage to all those blocking creatures but in that case can’t assign any damage to the
/// player or planeswalker it’s attacking.
///
/// 702.19d
///
/// If an attacking creature with trample or trample over planeswalkers is blocked, but there are no
/// creatures blocking it when damage is assigned, its damage is assigned to the defending player
/// and/or planeswalker as though all blocking creatures have been assigned lethal damage.
///
/// # Notes
///
/// With no creatures blocking it, `once` checks every member of an empty set and holds: that is
/// 702.19d's “as though all blocking creatures have been assigned lethal damage”.
///
/// Planeswalkers and battles are not modelled: 702.19b's "the player, planeswalker, or battle the
/// creature is attacking" is only ever the defending player, so trample damage cannot be assigned
/// to a planeswalker or a battle.
///
/// The 702.19b check omits "damage from other creatures that's being assigned during the same
/// combat damage step": lethal damage is checked for each attacker on its own, without other
/// assignments made in that damage step, so a blocker shared by two attackers gets more damage
/// assigned to it than the CR allows.
///
/// Trample over planeswalkers is a separate keyword and is not modelled: 702.19c's "variant of
/// trample that modifies the rules for assigning combat damage to planeswalkers", 702.19e's
/// planeswalker-removed-from-combat exception and 702.19f's "none of its combat damage can be
/// assigned to the defending player" all require an attacked planeswalker, which the engine does
/// not support.
#[must_use]
pub fn trample() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.19/trample");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.may(&assign_combat_damage())
            .to(attacked_by(THIS))
            .once(each(creature_blocking(THIS)).is_assigned(LETHAL_DAMAGE))
    ]
}

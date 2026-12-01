use crate::cards;
use crate::events;
use crate::rules;

/// 510.1c. A blocked creature assigns its combat damage to the creatures blocking it. If no
/// creatures are currently blocking it (if, for example, they were destroyed or removed from
/// combat), it assigns no combat damage. If exactly one creature is blocking it, it assigns all
/// its combat damage to that creature. If two or more creatures are blocking it, it assigns its
/// combat damage to those creatures divided as its controller chooses among them.
///
/// # Notes
///
/// This restriction covers the blocked-attacker direction only: the target of an
/// `AssignCombatDamage` must block its source (`Blocking` is stored on the blocker and lists
/// the attackers it blocks, so the target points to the source through it). The
/// blocking-creature direction (510.1d) is enforced procedurally through the legal targets of
/// each `RequiredCombatDamage` choice, not through this restriction.
pub fn r510_1c_assign_combat_damage() -> Vec<rules::Restriction> {
    vec![
        events::assign_combat_damage::NOT_A_BLOCKER.restriction(
            rules::points_to::<cards::Blocking>(events::AssignCombatDamage::SOURCE)
                .of(events::AssignCombatDamage::TARGET),
        ),
    ]
}

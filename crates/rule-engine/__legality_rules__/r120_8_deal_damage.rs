use crate::events;
use crate::rules;

/// 120.8. If a source would deal 0 damage, it does not deal damage at all. That means
/// abilities that trigger on damage being dealt won't trigger. It also means that
/// replacement effects that would increase the damage dealt by that source, or would have
/// that source deal that damage to a different object or player, have no event to replace,
/// so they have no effect.
pub fn r120_8_deal_damage() -> Vec<rules::Restriction> {
    vec![
        events::deal_damage::NONZERO_DAMAGE
            .restriction(events::DealDamage::AMOUNT.is(rules::Value(1).or_more())),
    ]
}

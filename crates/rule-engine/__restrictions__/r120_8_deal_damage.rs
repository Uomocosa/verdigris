use crate::rules::prelude::*;

/// 120.8. If a source would deal 0 damage, it does not deal damage at all. That means
/// abilities that trigger on damage being dealt won’t trigger. It also means that
/// replacement effects that would increase the damage dealt by that source, or would have
/// that source deal that damage to a different object or player, have no event to replace,
/// so they have no effect.
pub fn r120_8_deal_damage() -> Vec<rules::Restriction> {
    vec![forbid(DealDamage::AMOUNT.is_amount(rules::exactly(0))).citing(deal_damage::ZERO_DAMAGE)]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;

    use super::*;
    use magic_vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let restrictions = r120_8_deal_damage();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id.card, "120.8/zero-damage");
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(DealDamage::ID, X, Y, deal_damage::ZERO_DAMAGE)
                <- candidate(DealDamage::ID, X, Y), event_arg(amount, A), A == 0,
                   !waived(DealDamage::ID, X, Y, deal_damage::ZERO_DAMAGE);
        ];
        assert_datalog!(r120_8_deal_damage(), datalog_rules);
    }
}

use crate::events;
use crate::terms;

pub fn event_restrictions() -> Vec<terms::Restriction> {
    vec![
        events::deal_damage::NONZERO_DAMAGE
            .restriction(events::DealDamage::AMOUNT.is(terms::Value(1).or_more())),
    ]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::events;

    use super::event_restrictions;

    #[test]
    fn test_usage() {
        let restrictions = event_restrictions();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, events::deal_damage::NONZERO_DAMAGE);
        assert_eq!(
            restrictions[0].condition,
            events::DealDamage::AMOUNT.is(terms::Value(1).or_more())
        );
    }
}

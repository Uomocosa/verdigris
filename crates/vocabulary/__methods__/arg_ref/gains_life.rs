use crate::terms;

pub fn gains_life(who: terms::ArgRef, amount: impl Into<terms::Amount>) -> terms::EventTemplate {
    terms::EventTemplate::GainLife {
        who,
        amount: amount.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::gains_life;

    #[test]
    fn test_usage() {
        assert_eq!(
            gains_life(events::DealDamage::SOURCE.controller(), 3),
            terms::EventTemplate::GainLife {
                who: events::DealDamage::SOURCE.controller(),
                amount: terms::Amount::Fixed(3),
            }
        );
    }
}

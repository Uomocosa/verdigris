use crate::cards;

pub fn automatic_pay_mana(pool: &mut cards::ManaPool, cost: cards::Cost) -> cards::AutoPay {
    if cost.variable > 0 || cost.phyrexian_total() > 0 {
        return cards::AutoPay::Ambiguous;
    }
    if pool.pay(cost) {
        cards::AutoPay::Paid
    } else {
        cards::AutoPay::Impossible
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::mana;

    use super::automatic_pay_mana;

    #[test]
    fn test_usage() {
        let mut pool = mana![R, G];
        assert_eq!(
            automatic_pay_mana(&mut pool, cost![1, R]),
            cards::AutoPay::Paid
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![R];
        assert_eq!(
            automatic_pay_mana(&mut pool, cost![R, R]),
            cards::AutoPay::Impossible
        );
        assert_eq!(pool, mana![R]);
        let mut pool = mana![R];
        assert_eq!(
            automatic_pay_mana(&mut pool, cost![R].with_variable()),
            cards::AutoPay::Ambiguous
        );
        assert_eq!(pool, mana![R]);
        let mut pool = mana![R];
        assert_eq!(
            automatic_pay_mana(&mut pool, cost![R].with_phyrexian(cards::Color::Red)),
            cards::AutoPay::Ambiguous
        );
        assert_eq!(pool, mana![R]);
        let mut pool = mana![C];
        assert_eq!(
            automatic_pay_mana(&mut pool, cost![C]),
            cards::AutoPay::Paid
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
    }
}

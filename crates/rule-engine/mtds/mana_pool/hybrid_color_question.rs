use crate::cards;
use magic_vocabulary::logic;

pub fn hybrid_color_question(
    pool: &cards::ManaPool,
    cost: cards::Mana,
    has_mana_source: bool,
) -> Option<cards::HybridColorChoice> {
    let payable = |candidate: cards::Mana| {
        let mut trial = *pool;
        trial.pay(candidate)
    };
    let mut current = cost;
    loop {
        let mut next_slot = None;
        for (slot, count) in current.hybrid.iter().enumerate() {
            if *count > 0 {
                next_slot = Some(slot);
                break;
            }
        }
        let slot = next_slot?;
        let (first, second) = logic::hybrid_pair(slot)?;
        let paid_with_first = current.paying_one_hybrid_with(slot, first);
        let paid_with_second = current.paying_one_hybrid_with(slot, second);
        let first_is_payable = has_mana_source || payable(paid_with_first);
        let second_is_payable = has_mana_source || payable(paid_with_second);
        bevy::log::trace!(
            target: "verdigris::107.4e",
            slot,
            first = ?first,
            second = ?second,
            first_is_payable,
            second_is_payable,
            has_mana_source,
            "107.4e: whether the next hybrid symbol needs the payer's choice of colour"
        );
        if first_is_payable && second_is_payable {
            return Some(cards::HybridColorChoice {
                cost: current,
                slot,
                paid_with_first,
                paid_with_second,
            });
        }
        if first_is_payable {
            current = paid_with_first;
        } else if second_is_payable {
            current = paid_with_second;
        } else {
            return None;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::mana;

    use super::hybrid_color_question;

    #[test]
    fn test_usage() {
        let both = hybrid_color_question(&mana![W, B], cost![W / B, W / B], false)
            .expect("both colours leave the cost payable");
        assert_eq!(both.cost, cost![W / B, W / B]);
        assert_eq!(both.paid_with_first, cost![W, W / B]);
        assert_eq!(both.paid_with_second, cost![B, W / B]);
        assert!(
            hybrid_color_question(&mana![W], cost![W / B], false).is_none(),
            "107.4e: only white can pay, so the engine takes it without a question"
        );
        let after_silent = hybrid_color_question(&mana![W, U, R], cost![W / B, U / R], false)
            .expect("the second symbol can be paid either way once the first is fixed");
        assert_eq!(
            after_silent.cost,
            cost![W, U / R],
            "107.4e: the first symbol is silently paid with white, the only colour that can pay it"
        );
        assert_eq!(after_silent.paid_with_first, cost![W, U]);
        assert_eq!(after_silent.paid_with_second, cost![W, R]);
        assert!(
            hybrid_color_question(&cards::ManaPool::EMPTY, cost![W / B], true).is_some(),
            "601.2b: with a mana source untapped, the announcement precedes the mana window"
        );
        assert!(
            hybrid_color_question(&mana![G], cost![W / B], false).is_none(),
            "118.3: neither colour can pay the cost"
        );
    }
}

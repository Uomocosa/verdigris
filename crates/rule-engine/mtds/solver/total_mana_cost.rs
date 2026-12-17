use crate::cards;

pub fn total_mana_cost(
    base: cards::Cost,
    increases: &[cards::Cost],
    reductions: &[cards::Cost],
) -> cards::Cost {
    let mut total = base;
    for increase in increases {
        total = total.increased_by(*increase);
    }
    for reduction in reductions {
        total = total.reduced_by(*reduction);
    }
    total
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;

    use super::total_mana_cost;

    #[test]
    fn test_usage() {
        assert_eq!(total_mana_cost(cost![2, R], &[], &[]), cost![2, R]);
        assert_eq!(total_mana_cost(cost![R], &[cost![1]], &[]), cost![1, R]);
        assert_eq!(
            total_mana_cost(cost![1], &[cost![R]], &[cost![R]]),
            cost![1],
            "601.2f: increases are added before reductions are subtracted"
        );
        assert_eq!(
            total_mana_cost(cost![1], &[], &[cost![5]]),
            cards::Cost::default()
        );
        assert_eq!(
            total_mana_cost(cost![3, W], &[], &[cost![W, W], cost![1]]),
            cost![1]
        );
        assert_eq!(
            total_mana_cost(cost![3, W], &[], &[cost![1], cost![W, W]]),
            cost![1],
            "118.7a-d: both orders spill one white mana into generic"
        );
    }
}

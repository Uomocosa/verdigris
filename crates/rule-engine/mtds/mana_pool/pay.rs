use crate::cards;
use crate::constants;

pub fn pay(pool: &mut cards::ManaPool, cost: cards::Cost) -> bool {
    let mut remaining = *pool;
    let mandatory = [
        (cost.white, cards::Color::White),
        (cost.blue, cards::Color::Blue),
        (cost.black, cards::Color::Black),
        (cost.red, cards::Color::Red),
        (cost.green, cards::Color::Green),
    ];
    for (needed, color) in mandatory {
        for _ in 0..needed {
            if !remaining.take_one(color) {
                return false;
            }
        }
    }
    if remaining.colorless < u32::from(cost.colorless) {
        return false;
    }
    remaining.colorless = remaining.colorless.saturating_sub(u32::from(cost.colorless));
    if !remaining.assign_hybrid_phyrexian(cost) {
        return false;
    }
    if !remaining.assign_hybrid(cost) {
        return false;
    }
    let total = remaining
        .white
        .saturating_add(remaining.blue)
        .saturating_add(remaining.black)
        .saturating_add(remaining.red)
        .saturating_add(remaining.green)
        .saturating_add(remaining.colorless);
    if total < cost.generic {
        return false;
    }
    let mut generic_left = cost.generic.saturating_sub(remaining.colorless.min(cost.generic));
    remaining.colorless = remaining.colorless.saturating_sub(cost.generic);
    for color in constants::GENERIC_COST_COLOR_ORDER {
        let amount = match color {
            cards::Color::White => &mut remaining.white,
            cards::Color::Blue => &mut remaining.blue,
            cards::Color::Black => &mut remaining.black,
            cards::Color::Red => &mut remaining.red,
            cards::Color::Green => &mut remaining.green,
        };
        let spent = generic_left.min(*amount);
        *amount = (*amount).saturating_sub(spent);
        generic_left = generic_left.saturating_sub(spent);
    }
    bevy::log::trace!(
        target: "verdigris::601.2h",
        ?remaining,
        "601.2h/107.4e/107.4f: the cost was paid from the pool, a hybrid or hybrid Phyrexian symbol with one mana of either component color"
    );
    *pool = remaining;
    true
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::mana;

    use super::pay;

    #[test]
    fn test_usage() {
        let mut pool = mana![1, B, B];
        assert!(pay(&mut pool, cost![1, B, B]));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        assert!(!pay(&mut pool, cost![B]));
        let mut pool = mana![G, G];
        assert!(pay(&mut pool, cost![1, G]));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![R];
        assert!(!pay(&mut pool, cost![C]));
        let mut pool = mana![C];
        assert!(pay(&mut pool, cost![C]));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![C, R];
        assert!(pay(&mut pool, cost![1, C]));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![R, R];
        assert!(!pay(&mut pool, cost![1, C]));
        let hybrid_phyrexian = cards::Cost {
            generic: 2,
            green: 1,
            blue: 1,
            ..cards::Cost::default()
        }
        .with_phyrexian_hybrid(cards::Color::Green, cards::Color::Blue);
        let mut pool = mana![2, G, G, U];
        assert!(
            pay(&mut pool, hybrid_phyrexian),
            "107.4f: paid with green mana for the hybrid symbol"
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![2, G, U, U];
        assert!(
            pay(&mut pool, hybrid_phyrexian),
            "107.4f: paid with blue mana for the hybrid symbol"
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![2, G, U];
        assert!(!pay(&mut pool, hybrid_phyrexian));
        assert_eq!(
            pool,
            mana![2, G, U],
            "601.2h: a failed payment leaves the pool alone"
        );
        let mut pool = mana![R];
        assert!(pay(
            &mut pool,
            cards::Cost::default().with_phyrexian(cards::Color::Red)
        ));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let kaheera = cards::Cost {
            generic: 1,
            ..cards::Cost::default()
        }
        .with_hybrid(cards::Color::Green, cards::Color::White)
        .with_hybrid(cards::Color::Green, cards::Color::White);
        let mut pool = mana![1, W, W];
        assert!(
            pay(&mut pool, kaheera),
            "107.4e: {{G/W}}{{G/W}} paid with {{W}}{{W}}"
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![1, G, G];
        assert!(
            pay(&mut pool, kaheera),
            "107.4e: {{G/W}}{{G/W}} paid with {{G}}{{G}}"
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![1, G, W];
        assert!(
            pay(&mut pool, kaheera),
            "107.4e: {{G/W}}{{G/W}} paid with {{G}}{{W}}"
        );
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![1, W, R];
        assert!(
            !pay(&mut pool, kaheera),
            "107.4e: red pays for neither half"
        );
        assert_eq!(
            pool,
            mana![1, W, R],
            "601.2h: a failed payment leaves the pool alone"
        );
    }
}

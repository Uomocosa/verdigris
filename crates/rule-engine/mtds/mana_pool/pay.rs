use crate::cards;
use crate::constants;

pub fn pay(pool: &mut cards::ManaPool, cost: cards::Cost) -> bool {
    let white = u32::from(cost.white);
    let blue = u32::from(cost.blue);
    let black = u32::from(cost.black);
    let red = u32::from(cost.red);
    let green = u32::from(cost.green);
    let colorless = u32::from(cost.colorless);
    let leftover_colored = pool
        .white
        .saturating_sub(white)
        .saturating_add(pool.blue.saturating_sub(blue))
        .saturating_add(pool.black.saturating_sub(black))
        .saturating_add(pool.red.saturating_sub(red))
        .saturating_add(pool.green.saturating_sub(green));
    let affordable = pool.white >= white
        && pool.blue >= blue
        && pool.black >= black
        && pool.red >= red
        && pool.green >= green
        && pool.colorless >= colorless
        && leftover_colored.saturating_add(pool.colorless.saturating_sub(colorless))
            >= cost.generic;
    if !affordable {
        return false;
    }
    pool.white = pool.white.saturating_sub(white);
    pool.blue = pool.blue.saturating_sub(blue);
    pool.black = pool.black.saturating_sub(black);
    pool.red = pool.red.saturating_sub(red);
    pool.green = pool.green.saturating_sub(green);
    pool.colorless = pool.colorless.saturating_sub(colorless);
    let mut generic_left = cost.generic.saturating_sub(pool.colorless.min(cost.generic));
    pool.colorless = pool.colorless.saturating_sub(cost.generic);
    for color in constants::GENERIC_COST_COLOR_ORDER {
        let amount = match color {
            cards::Color::White => &mut pool.white,
            cards::Color::Blue => &mut pool.blue,
            cards::Color::Black => &mut pool.black,
            cards::Color::Red => &mut pool.red,
            cards::Color::Green => &mut pool.green,
        };
        let spent = generic_left.min(*amount);
        *amount = (*amount).saturating_sub(spent);
        generic_left = generic_left.saturating_sub(spent);
    }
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
    }
}

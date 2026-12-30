use crate::logic;
use crate::terms;

pub fn paying_one_hybrid_with(cost: logic::Mana, slot: usize, color: terms::Color) -> logic::Mana {
    let mut mana = cost;
    let Some((first, second)) = logic::hybrid_pair(slot) else {
        return mana;
    };
    if color != first && color != second {
        return mana;
    }
    let Some(count) = mana.hybrid.get_mut(slot) else {
        return mana;
    };
    if *count == 0 {
        return mana;
    }
    *count = count.saturating_sub(1);
    match color {
        terms::Color::White => mana.white = mana.white.saturating_add(1),
        terms::Color::Blue => mana.blue = mana.blue.saturating_add(1),
        terms::Color::Black => mana.black = mana.black.saturating_add(1),
        terms::Color::Red => mana.red = mana.red.saturating_add(1),
        terms::Color::Green => mana.green = mana.green.saturating_add(1),
    }
    mana
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::paying_one_hybrid_with;

    #[test]
    fn test_usage() {
        let slot = logic::hybrid_index(terms::Color::White, terms::Color::Blue);
        assert_eq!(
            paying_one_hybrid_with(cost![W / U, W / U], slot, terms::Color::White),
            cost![W, W / U],
            "107.4e: one symbol is paid with white, the other stays hybrid"
        );
        assert_eq!(
            paying_one_hybrid_with(cost![W / U, W / U], slot, terms::Color::Blue),
            cost![U, W / U],
            "107.4e: one symbol is paid with blue, the other stays hybrid"
        );
        assert_eq!(
            paying_one_hybrid_with(cost![W / U], slot, terms::Color::Green),
            cost![W / U],
            "107.4e: green is not one of the symbol's two halves"
        );
        assert_eq!(
            paying_one_hybrid_with(cost![W], slot, terms::Color::White),
            cost![W],
            "107.4e: a slot with no symbol left leaves the cost unchanged"
        );
    }
}

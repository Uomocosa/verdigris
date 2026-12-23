use crate::cards;

pub const fn give_back_one(pool: &mut cards::ManaPool, color: cards::Color) {
    let field = match color {
        cards::Color::White => &mut pool.white,
        cards::Color::Blue => &mut pool.blue,
        cards::Color::Black => &mut pool.black,
        cards::Color::Red => &mut pool.red,
        cards::Color::Green => &mut pool.green,
    };
    *field = field.saturating_add(1);
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;

    use super::give_back_one;

    #[test]
    fn test_usage() {
        let mut pool = cards::ManaPool::EMPTY;
        give_back_one(&mut pool, cards::Color::Blue);
        assert_eq!(pool, mana![U]);
    }
}

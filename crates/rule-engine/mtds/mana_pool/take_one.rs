use crate::cards;

pub const fn take_one(pool: &mut cards::ManaPool, color: cards::Color) -> bool {
    let field = match color {
        cards::Color::White => &mut pool.white,
        cards::Color::Blue => &mut pool.blue,
        cards::Color::Black => &mut pool.black,
        cards::Color::Red => &mut pool.red,
        cards::Color::Green => &mut pool.green,
    };
    if *field > 0 {
        *field = field.saturating_sub(1);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;

    use super::take_one;

    #[test]
    fn test_usage() {
        let mut pool = mana![G];
        assert!(take_one(&mut pool, cards::Color::Green));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        assert!(!take_one(&mut pool, cards::Color::Green));
        assert_eq!(pool, cards::ManaPool::EMPTY);
    }
}

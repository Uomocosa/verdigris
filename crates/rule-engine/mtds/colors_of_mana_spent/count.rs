use crate::stack;

pub fn count(spent: stack::ColorsOfManaSpent) -> u32 {
    let stack::ColorsOfManaSpent(pool) = spent;
    let amounts = [pool.white, pool.blue, pool.black, pool.red, pool.green];
    u32::try_from(amounts.iter().filter(|amount| **amount > 0).count()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::stack::ColorsOfManaSpent;

    use super::count;

    #[test]
    fn test_usage() {
        assert_eq!(count(ColorsOfManaSpent::default()), 0);
        assert_eq!(count(ColorsOfManaSpent(mana![W, B, G])), 3);
        assert_eq!(count(ColorsOfManaSpent(mana![R, R])), 1);
    }
}

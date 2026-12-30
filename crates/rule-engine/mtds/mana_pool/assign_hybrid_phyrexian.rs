use crate::cards;

pub fn assign_hybrid_phyrexian(pool: &mut cards::ManaPool, cost: cards::Mana) -> bool {
    let hybrids: Vec<(cards::Color, cards::Color)> = cost
        .phyrexian_symbols()
        .iter()
        .filter_map(|symbol| match symbol {
            magic_vocabulary::terms::ManaSymbol::PhyrexianHybrid(first, second) => {
                Some((*first, *second))
            }
            _ => None,
        })
        .collect();
    let mut stage = vec![0u8; hybrids.len()];
    let mut taken: Vec<Option<cards::Color>> = vec![None; hybrids.len()];
    let mut index = 0usize;
    loop {
        if index == hybrids.len() {
            return true;
        }
        let Some((first, second)) = hybrids.get(index).copied() else {
            return false;
        };
        let current_stage = stage.get(index).copied().unwrap_or(2);
        if index == 0 && current_stage == 2 {
            return false;
        }
        match current_stage {
            0 => {
                if pool.take_one(first) {
                    if let Some(slot) = stage.get_mut(index) {
                        *slot = 1;
                    }
                    if let Some(slot) = taken.get_mut(index) {
                        *slot = Some(first);
                    }
                    index = index.saturating_add(1);
                } else if pool.take_one(second) {
                    if let Some(slot) = stage.get_mut(index) {
                        *slot = 3;
                    }
                    if let Some(slot) = taken.get_mut(index) {
                        *slot = Some(second);
                    }
                    index = index.saturating_add(1);
                } else {
                    if let Some(slot) = stage.get_mut(index) {
                        *slot = 2;
                    }
                    if index == 0 {
                        return false;
                    }
                    index = index.saturating_sub(1);
                }
            }
            1 => {
                let held = taken.get_mut(index).and_then(Option::take);
                if let Some(color) = held {
                    pool.give_back_one(color);
                }
                if pool.take_one(second) {
                    if let Some(slot) = stage.get_mut(index) {
                        *slot = 3;
                    }
                    if let Some(slot) = taken.get_mut(index) {
                        *slot = Some(second);
                    }
                    index = index.saturating_add(1);
                } else {
                    if let Some(slot) = stage.get_mut(index) {
                        *slot = 2;
                    }
                    if index == 0 {
                        return false;
                    }
                    index = index.saturating_sub(1);
                }
            }
            _ => {
                let held = taken.get_mut(index).and_then(Option::take);
                if let Some(color) = held {
                    pool.give_back_one(color);
                }
                if let Some(slot) = stage.get_mut(index) {
                    *slot = 2;
                }
                if index == 0 {
                    return false;
                }
                index = index.saturating_sub(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;

    use super::assign_hybrid_phyrexian;

    #[test]
    fn test_usage() {
        let cost =
            cards::Mana::default().with_phyrexian_hybrid(cards::Color::Green, cards::Color::Blue);
        let mut pool = mana![G];
        assert!(assign_hybrid_phyrexian(&mut pool, cost));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![U];
        assert!(assign_hybrid_phyrexian(&mut pool, cost));
        assert_eq!(pool, cards::ManaPool::EMPTY);
        let mut pool = mana![R];
        assert!(!assign_hybrid_phyrexian(&mut pool, cost));
        assert_eq!(pool, mana![R]);
    }
}

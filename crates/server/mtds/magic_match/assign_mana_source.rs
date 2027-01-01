use crate::MagicMatch;

pub fn assign_mana_source(
    slot: usize,
    fits: &[Vec<usize>],
    seen: &mut Vec<usize>,
    paid_by: &mut Vec<Option<usize>>,
) -> bool {
    for source in fits.get(slot).into_iter().flatten().copied() {
        if seen.contains(&source) {
            continue;
        }
        seen.push(source);
        let payer = paid_by.get(source).copied().flatten();
        if payer.is_none_or(|other| MagicMatch::assign_mana_source(other, fits, seen, paid_by))
            && let Some(held) = paid_by.get_mut(source)
        {
            *held = Some(slot);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::assign_mana_source;

    #[test]
    fn test_usage() {
        let fits = [vec![0, 1], vec![0]];
        let mut paid_by = vec![None, None];
        for slot in [0, 1] {
            assert!(assign_mana_source(
                slot,
                &fits,
                &mut Vec::new(),
                &mut paid_by
            ));
        }
        assert_eq!(
            paid_by,
            [Some(1), Some(0)],
            "the first cost moves to the other land"
        );
    }
}

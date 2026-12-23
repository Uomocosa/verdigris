use crate::abilities;

pub fn number_replacement_pairs(
    pairs: &mut abilities::PairNumbering,
    abilities: &mut [abilities::Continuous],
) {
    abilities
        .iter_mut()
        .filter(|ability| ability.modification.exiles_as_replacement())
        .for_each(|ability| ability.pair = Some(pairs.open_pair()));
}

#[cfg(test)]
mod tests {
    use crate::abilities::PairNumbering;

    use super::number_replacement_pairs;

    #[test]
    fn test_usage() {
        let mut pairs = PairNumbering::default();
        number_replacement_pairs(&mut pairs, &mut []);
        assert_eq!(pairs.opened, 0, "no abilities, so no pair is opened");
    }
}

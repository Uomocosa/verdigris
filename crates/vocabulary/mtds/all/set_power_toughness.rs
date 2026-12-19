use crate::terms;

pub fn set_power_toughness(all: &terms::All, power: i32, toughness: i32) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::SetPowerToughness { power, toughness }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::terms;

    use super::set_power_toughness;

    #[test]
    fn test_usage() {
        let ability = set_power_toughness(&card_text::all(creature()), 0, 0);
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::SetPowerToughness {
                power: 0,
                toughness: 0,
            })
        );
    }
}

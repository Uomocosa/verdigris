use crate::logic;
use crate::terms;

pub fn base_pt(all: &logic::ObjectsGroup, pt: terms::PowerToughness) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::SetPowerToughness {
            power: pt.power,
            toughness: pt.toughness,
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::pt;
    use crate::terms;

    use super::base_pt;

    #[test]
    fn test_usage() {
        let ability = base_pt(&card_text::all(creature()), pt!(0, 0));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::SetPowerToughness {
                power: 0,
                toughness: 0
            })
        );
    }
}

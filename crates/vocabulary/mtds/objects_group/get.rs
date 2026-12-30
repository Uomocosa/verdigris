use crate::logic;
use crate::terms;

pub fn get(all: &logic::ObjectsGroup, pt: terms::PowerToughness) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(terms::Layered::ModifyPT {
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

    use super::get;

    #[test]
    fn test_usage() {
        let ability = get(&card_text::all(creature()), pt!(1, 1));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::ModifyPT {
                power: 1,
                toughness: 1,
            })
        );
    }
}

use crate::effects;
use crate::terms;

pub fn get_pt(all: &terms::All, power: i32, toughness: i32) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Characteristic(effects::Layered::ModifyPT {
            power,
            toughness,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::creature;
    use crate::effects;

    use super::get_pt;

    #[test]
    fn test_usage() {
        let ability = get_pt(&card_text::all(creature()), 1, 1);
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::ModifyPT {
                power: 1,
                toughness: 1,
            })
        );
    }
}

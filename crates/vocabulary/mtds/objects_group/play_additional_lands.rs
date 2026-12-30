use crate::logic;
use crate::terms;

pub fn play_additional_lands(all: &logic::ObjectsGroup, count: u32) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::LandPlays>(),
            change: terms::Change::Increase(count),
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::terms;

    use crate::logic;

    use crate::card_text;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).play_additional_lands(2);
        assert_eq!(ability.filter, logic::Filter::from(PLAYER));
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::LandPlays>(),
                change: terms::Change::Increase(2),
            })
        );
    }
}

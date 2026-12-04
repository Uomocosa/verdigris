use crate::terms;

pub fn play_additional_lands(all: &terms::All, count: u32) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::LandPlays>(),
            change: terms::Change::Increase(count),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::terms;

    use crate::logic;

    use crate::card_text;

    use super::play_additional_lands;

    #[test]
    fn test_usage() {
        let ability = play_additional_lands(&card_text::all(PLAYER), 2);
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::LandPlays>(),
                change: terms::Change::Increase(2),
            })
        );
    }
}

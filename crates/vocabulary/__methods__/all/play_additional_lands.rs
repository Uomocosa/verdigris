use crate::effects;
use crate::rules;
use crate::terms;

pub fn play_additional_lands(all: &terms::All, count: u32) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::value::<rules::LandPlays>(),
            change: rules::Change::Increase(count),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::effects;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::play_additional_lands;

    #[test]
    fn test_usage() {
        let ability = play_additional_lands(&card_text::all(PLAYER), 2);
        assert_eq!(
            ability.filter,
            effects::Filter::player() & effects::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::value::<rules::LandPlays>(),
                change: rules::Change::Increase(2),
            })
        );
    }
}

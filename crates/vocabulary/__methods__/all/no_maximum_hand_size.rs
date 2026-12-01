use crate::effects;
use crate::rules;
use crate::terms;

pub fn no_maximum_hand_size(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::value::<rules::MaximumHandSize>(),
            change: rules::Change::NoMaximum,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::effects;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::no_maximum_hand_size;

    #[test]
    fn test_usage() {
        let ability = no_maximum_hand_size(&card_text::all(PLAYER));
        assert_eq!(
            ability.filter,
            effects::Filter::player() & effects::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::value::<rules::MaximumHandSize>(),
                change: rules::Change::NoMaximum,
            })
        );
    }
}

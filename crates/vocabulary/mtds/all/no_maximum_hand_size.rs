use crate::terms;

pub fn no_maximum_hand_size(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::MaximumHandSize>(),
            change: terms::Change::NoMaximum,
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::terms;

    use crate::logic;

    use crate::card_text;

    use super::no_maximum_hand_size;

    #[test]
    fn test_usage() {
        let ability = no_maximum_hand_size(&card_text::all(PLAYER));
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::MaximumHandSize>(),
                change: terms::Change::NoMaximum,
            })
        );
    }
}

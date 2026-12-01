use crate::terms;

pub fn can_block_an_additional_creature(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::BlocksPerCreature>(),
            change: terms::Change::Increase(1),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::card_text;

    use crate::creature;

    use super::can_block_an_additional_creature;

    #[test]
    fn test_usage() {
        let ability = can_block_an_additional_creature(&card_text::all(creature()));
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::BlocksPerCreature>(),
                change: terms::Change::Increase(1),
            })
        );
    }
}

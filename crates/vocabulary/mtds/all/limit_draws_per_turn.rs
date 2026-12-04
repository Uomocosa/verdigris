use crate::terms;

pub fn limit_draws_per_turn(all: &terms::All, count: u32) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::value::<terms::DrawsPerTurn>(),
            change: terms::Change::Set(count),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::terms;

    use crate::logic;

    use crate::card_text;

    use super::limit_draws_per_turn;

    #[test]
    fn test_usage() {
        let ability = limit_draws_per_turn(&card_text::all(PLAYER), 1);
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::value::<terms::DrawsPerTurn>(),
                change: terms::Change::Set(1),
            })
        );
    }
}

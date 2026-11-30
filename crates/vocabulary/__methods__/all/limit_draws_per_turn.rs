use crate::abilities;
use crate::effects;
use crate::rules;
use crate::statics;

pub fn limit_draws_per_turn(all: &statics::All, count: u32) -> abilities::Continuous {
    abilities::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::value::<rules::DrawsPerTurn>(),
            change: rules::Change::Set(count),
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::rules;
    use crate::rules::PLAYER;
    use crate::statics;

    use super::limit_draws_per_turn;

    #[test]
    fn test_usage() {
        let ability = limit_draws_per_turn(&statics::all(PLAYER), 1);
        assert_eq!(
            ability.filter,
            effects::Filter::player() & effects::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::value::<rules::DrawsPerTurn>(),
                change: rules::Change::Set(1),
            })
        );
    }
}

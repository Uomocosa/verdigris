use crate::effects;
use crate::events;
use crate::rules;
use crate::terms;

pub fn dont_lose_unspent_mana(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::event::<events::LoseUnspentMana>(),
            change: rules::Change::Skip {
                when: rules::Condition::True,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::PLAYER;

    use super::dont_lose_unspent_mana;

    #[test]
    fn test_usage() {
        let ability = dont_lose_unspent_mana(&card_text::all(PLAYER));
        assert_eq!(
            ability.filter,
            effects::Filter::player() & effects::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::LoseUnspentMana>(),
                change: rules::Change::Skip {
                    when: rules::Condition::True,
                },
            }),
        );
    }
}

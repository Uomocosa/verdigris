use crate::events;
use crate::logic;
use crate::terms;

pub fn dont_lose_unspent_mana(all: &terms::All) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::LoseUnspentMana>(),
            change: terms::Change::Skip {
                when: logic::Condition::True,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::events;

    use super::dont_lose_unspent_mana;

    #[test]
    fn test_usage() {
        let ability = dont_lose_unspent_mana(&card_text::all(PLAYER));
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::LoseUnspentMana>(),
                change: terms::Change::Skip {
                    when: logic::Condition::True,
                },
            }),
        );
    }
}

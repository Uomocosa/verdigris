use crate::events;
use crate::logic;
use crate::terms;

pub fn dont_lose_unspent_mana(all: &logic::ObjectsGroup) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::LoseUnspentMana>(),
            change: terms::Change::Skip {
                when: logic::Condition::True,
            },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::events;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).dont_lose_unspent_mana();
        assert_eq!(ability.filter, logic::Filter::from(PLAYER));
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

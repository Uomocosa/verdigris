use crate::logic;
use crate::terms;

pub fn instead<E: logic::event::Event>(
    would: logic::Would<E>,
    then: impl Into<terms::Then>,
) -> terms::Continuous {
    terms::Continuous {
        filter: would.filter,
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Instead {
                holder: would.holder,
                when: would.when,
                then: then.into(),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use crate::creature;
    use crate::events;

    use super::instead;

    #[test]
    fn test_usage() {
        let ability = instead(
            logic::Would::<events::DrawFromEmptyLibrary>::of(creature()),
            vec![card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER)],
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Effects(vec![
                        card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
                    ]),
                },
            })
        );
    }

    #[test]
    fn bare_template_is_not_optional() {
        let ability = instead(
            logic::Would::<events::DrawFromEmptyLibrary>::of(creature()),
            card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::True,
                    then: terms::Then::Effects(vec![
                        card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
                    ]),
                },
            })
        );
    }
}

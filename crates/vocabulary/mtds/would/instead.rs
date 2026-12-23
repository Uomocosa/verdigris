use crate::logic;
use crate::terms;

pub fn instead<E: logic::event::Event + logic::RoleSet>(
    would: logic::Would<E>,
    then: impl Into<terms::Then>,
) -> terms::Continuous {
    terms::Continuous {
        filter: would.filter,
        as_long_as: None,
        functions_in: None,
        pair: None,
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
    use crate::logic::event::Event;
    use crate::terms;

    use crate::DRAW_FROM_EMPTY_LIBRARY;
    use crate::creature;
    use crate::events;

    use super::instead;

    #[test]
    fn test_usage() {
        let ability = instead(
            logic::Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY),
            vec![card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER)],
        );
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::from(DRAW_FROM_EMPTY_LIBRARY)
                        .of(events::DrawFromEmptyLibrary::HOLDER),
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
            logic::Would::of(creature(), DRAW_FROM_EMPTY_LIBRARY),
            card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DrawFromEmptyLibrary>(),
                change: terms::Change::Instead {
                    holder: events::DrawFromEmptyLibrary::PLAYER.into(),
                    when: logic::Condition::from(DRAW_FROM_EMPTY_LIBRARY)
                        .of(events::DrawFromEmptyLibrary::HOLDER),
                    then: terms::Then::Effects(vec![
                        card_text::win_the_game().affected_by(events::DrawFromEmptyLibrary::PLAYER),
                    ]),
                },
            })
        );
    }
}

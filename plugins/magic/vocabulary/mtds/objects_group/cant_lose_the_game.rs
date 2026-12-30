use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

pub fn cant_lose_the_game(all: &logic::ObjectsGroup) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<events::LoseGame>(),
            change: terms::Change::Restrict {
                holder: events::LoseGame::PLAYER.into(),
                restriction: logic::RestrictionId {
                    card: logic::RestrictionId::UNSET,
                    kind: "cant",
                    event: events::LoseGame::ID,
                }
                .restriction(!logic::Condition::True),
            },
        }),
    )
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    #[test]
    fn test_usage() {
        let ability = card_text::all(PLAYER).cant_lose_the_game();
        assert_eq!(ability.filter, logic::Filter::from(PLAYER));
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::LoseGame>(),
                change: terms::Change::Restrict {
                    holder: events::LoseGame::PLAYER.into(),
                    restriction: logic::RestrictionId {
                        card: logic::RestrictionId::UNSET,
                        kind: "cant",
                        event: events::LoseGame::ID,
                    }
                    .restriction(!logic::Condition::True),
                },
            })
        );
    }
}

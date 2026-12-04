use crate::logic;
use crate::logic::event::Event;
use crate::terms;

pub fn cant<E: Event>(all: &terms::All, holder: impl Into<terms::ArgRef>) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::event::<E>(),
            change: terms::Change::Restrict {
                holder: holder.into(),
                restriction: logic::RestrictionId {
                    card: logic::RestrictionId::UNSET,
                    kind: "cant",
                    event: E::ID,
                }
                .restriction(!logic::Condition::True),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::PLAYER;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use crate::card_text;

    use crate::events;

    use super::cant;

    #[test]
    fn test_usage() {
        let ability = cant::<events::Draw>(&card_text::all(PLAYER), events::Draw::PLAYER);
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Draw>(),
                change: terms::Change::Restrict {
                    holder: events::Draw::PLAYER.into(),
                    restriction: logic::RestrictionId {
                        card: logic::RestrictionId::UNSET,
                        kind: "cant",
                        event: events::Draw::ID,
                    }
                    .restriction(!logic::Condition::True),
                },
            })
        );
    }
}

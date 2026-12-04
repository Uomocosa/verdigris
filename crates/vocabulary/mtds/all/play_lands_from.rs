use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn play_lands_from(all: &terms::All, zone: terms::Zone) -> terms::Continuous {
    let when = match zone {
        terms::Zone::Owned { name, .. } => {
            card_text::in_zone(name.of(events::Play::PLAYER)).of(events::Play::CARD)
        }
        _ => !logic::Condition::True,
    };
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::play::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Play::PLAYER.into(),
                when,
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::PLAYER;
    use crate::YOU;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::play_lands_from;

    #[test]
    fn test_usage() {
        let ability = play_lands_from(&card_text::all(PLAYER), GRAVEYARD.of(YOU));
        assert_eq!(
            ability.filter,
            logic::Filter::player() & logic::Filter::controlled_by(PLAYER)
        );
        assert_eq!(
            ability.modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::play::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Play::PLAYER.into(),
                    when: card_text::in_zone(GRAVEYARD.of(events::Play::PLAYER))
                        .of(events::Play::CARD),
                },
            })
        );
    }
}

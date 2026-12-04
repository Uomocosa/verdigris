use crate::card_text;
use crate::events;
use crate::terms;

pub fn play_lands_from(all: &terms::All, zone: impl Into<terms::ZoneName>) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::play::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Play::PLAYER.into(),
                when: card_text::in_zone(zone.into(), events::Play::PLAYER).of(events::Play::CARD),
            },
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::PLAYER;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::play_lands_from;

    #[test]
    fn test_usage() {
        let ability = play_lands_from(&card_text::all(PLAYER), GRAVEYARD);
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
                    when: card_text::in_zone(GRAVEYARD.into(), events::Play::PLAYER)
                        .of(events::Play::CARD),
                },
            })
        );
    }
}

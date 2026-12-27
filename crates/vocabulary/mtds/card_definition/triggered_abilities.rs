use crate::keywords;
use crate::logic;
use crate::terms;

pub fn triggered_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = terms::TriggeredAbility> + '_ {
    definition.text.iter().enumerate().flat_map(move |(index, ability)| match ability {
        logic::Ability::Triggered(triggered) => vec![triggered.as_ref().clone()],
        _ => keywords::backup::with_printed_below(
            ability,
            definition.text.iter().skip(index.saturating_add(1)).cloned().collect(),
        )
        .into_iter()
        .collect(),
    })
}

#[cfg(test)]
mod tests {
    use crate::ENTER;
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::YOU;
    use crate::another_creature;
    use crate::keywords;
    use crate::testing;

    use super::triggered_abilities;

    #[test]
    fn test_usage() {
        let ability = card_text::whenever(another_creature().provided(ENTER), |_| YOU.gain_life(1));
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .triggered(ability.clone());
        assert_eq!(
            triggered_abilities(&definition).collect::<Vec<_>>(),
            [ability]
        );
    }

    #[test]
    fn test_backup_synthesizes_a_trigger_from_the_printed_text_below_it() {
        let definition = testing::SIGILED_SENTINEL.definition;
        let definition = definition();
        assert_eq!(
            definition.triggered_abilities().count(),
            1,
            "702.165a: backup is a triggered ability"
        );
        let bare = cards::creature(
            "Grizzly Bears",
            logic::Cost {
                generic: 1,
                green: 1,
                ..logic::Cost::default()
            },
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .keyword(keywords::vigilance());
        assert_eq!(
            bare.triggered_abilities().count(),
            0,
            "702.165a: a card without backup synthesizes no trigger"
        );
    }
}

use crate::logic;
use crate::terms;

pub fn triggered_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = terms::TriggeredAbility> + '_ {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Triggered(triggered) => Some(triggered.as_ref().clone()),
        _ => None,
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
    use crate::keywords;
    use crate::testing;
    use crate::{another, creature};

    use super::triggered_abilities;

    #[test]
    fn test_usage() {
        let ability =
            card_text::whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1));
        let definition = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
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
    fn test_backup_trigger_comes_from_its_keyword_with_the_text_below_it() {
        let definition = (testing::SIGILED_SENTINEL.definition)();
        assert_eq!(
            definition.triggered_abilities().count(),
            0,
            "702.165a: backup is no text triggered ability; its keyword expands to one"
        );
        let keywords: Vec<_> = definition.keywords().collect();
        let backup_keyword = keywords
            .iter()
            .find(|keyword| keyword.id == keywords::backup(1).id)
            .expect("Sigiled Sentinel prints backup");
        let abilities = backup_keyword.abilities();
        assert_eq!(
            abilities.len(),
            1,
            "702.165a: backup expands to its triggered ability"
        );
        let bare = cards::creature(
            "Grizzly Bears",
            logic::Mana {
                generic: 1,
                green: 1,
                ..logic::Mana::default()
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
            "702.165a: a card without backup has no backup trigger"
        );
    }
}

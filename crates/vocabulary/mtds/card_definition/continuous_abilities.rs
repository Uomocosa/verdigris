use crate::logic;
use crate::terms;

pub fn continuous_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = &terms::Continuous> {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Static(terms::StaticAbility::Continuous(continuous)) => {
            Some(continuous.as_ref())
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;

    use super::continuous_abilities;

    #[test]
    fn test_usage() {
        let vigilant =
            logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let continuous = card_text::all(creature()).gain(vigilant);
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
        .abilities([logic::Ability::from(continuous.clone())]);
        assert_eq!(
            continuous_abilities(&definition).cloned().collect::<Vec<_>>(),
            [continuous]
        );
    }
}

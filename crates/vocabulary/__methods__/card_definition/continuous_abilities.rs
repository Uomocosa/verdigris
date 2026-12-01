use crate::abilities;
use crate::cards;

pub fn continuous_abilities(
    definition: &cards::CardDefinition,
) -> impl Iterator<Item = &abilities::Continuous> {
    definition.text.iter().filter_map(|ability| match ability {
        abilities::Ability::Static(abilities::StaticAbility::Continuous(continuous)) => {
            Some(continuous.as_ref())
        }
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::abilities;
    use crate::cards;
    use crate::creature;
    use crate::statics;
    use crate::terms;

    use super::continuous_abilities;

    #[test]
    fn test_usage() {
        let vigilant =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let continuous = statics::all(creature()).gain(vigilant);
        let definition = cards::creature(
            "Grizzly Bears",
            cards::Cost {
                generic: 1,
                green: 1,
                ..cards::Cost::default()
            },
            cards::PowerToughness {
                power: 2,
                toughness: 2,
            },
        )
        .abilities([abilities::Ability::from(continuous.clone())]);
        assert_eq!(
            continuous_abilities(&definition).cloned().collect::<Vec<_>>(),
            [continuous]
        );
    }
}

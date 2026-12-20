use crate::logic;
use crate::terms;

pub fn replacement_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = &terms::Replacement> {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Static(terms::StaticAbility::Replacement(replacement)) => Some(replacement),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::replacement_abilities;

    #[test]
    fn test_usage() {
        let replacement = card_text::statics::enter_tapped();
        let definition = cards::land("Gruul Guildgate", [])
            .abilities([logic::Ability::from(replacement.clone())]);
        assert_eq!(
            replacement_abilities(&definition).cloned().collect::<Vec<_>>(),
            [replacement]
        );
        let bears = cards::creature(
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
        );
        assert_eq!(replacement_abilities(&bears).count(), 0);
    }
}

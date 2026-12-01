use crate::logic;
use crate::terms;

pub fn activated_abilities(
    definition: &logic::CardDefinition,
) -> impl Iterator<Item = &terms::ActivatedAbility> {
    definition.text.iter().filter_map(|ability| match ability {
        logic::Ability::Activated(activated) => Some(activated),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use super::activated_abilities;

    #[test]
    fn test_usage() {
        let ability = card_text::tap_add(logic::ManaType::Colorless);
        let definition =
            cards::land("Reliquary Tower", []).abilities([logic::Ability::from(ability)]);
        assert_eq!(
            activated_abilities(&definition).copied().collect::<Vec<_>>(),
            [ability]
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
        assert_eq!(activated_abilities(&bears).count(), 0);
    }
}

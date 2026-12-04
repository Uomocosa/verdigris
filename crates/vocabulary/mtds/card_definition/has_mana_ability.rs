use crate::logic;
use crate::terms;

pub fn has_mana_ability(definition: &logic::CardDefinition) -> bool {
    definition.type_line.land_types().next().is_some()
        || definition.activated_abilities().any(|ability| {
            matches!(
                ability,
                terms::ActivatedAbility::Mana {
                    cost: terms::ActivationCost {
                        permanent: Some(terms::PermanentActivation::Tap),
                        ..
                    },
                    ..
                }
            )
        })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use super::has_mana_ability;

    #[test]
    fn test_usage() {
        let forest =
            cards::land("Forest", [logic::LandType::Forest]).supertype(terms::Supertype::Basic);
        assert!(has_mana_ability(&forest));
        let tower = cards::land("Reliquary Tower", []).abilities([logic::Ability::from(
            card_text::tap_add(logic::ManaType::Colorless),
        )]);
        assert!(has_mana_ability(&tower));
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
        assert!(!has_mana_ability(&bears));
    }
}

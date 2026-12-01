use crate::cards;
use crate::terms;

pub fn has_mana_ability(definition: &cards::CardDefinition) -> bool {
    definition.type_line.land_types().next().is_some()
        || definition
            .activated_abilities()
            .any(|ability| ability.cost == terms::ActivationCost::Tap)
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::cards;

    use super::has_mana_ability;

    #[test]
    fn test_usage() {
        let forest =
            cards::land("Forest", [cards::LandType::Forest]).supertype(cards::Supertype::Basic);
        assert!(has_mana_ability(&forest));
        let tower = cards::land("Reliquary Tower", []).abilities([terms::Ability::from(
            card_text::tap_add(cards::ManaType::Colorless),
        )]);
        assert!(has_mana_ability(&tower));
        let bears = cards::creature(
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
        );
        assert!(!has_mana_ability(&bears));
    }
}

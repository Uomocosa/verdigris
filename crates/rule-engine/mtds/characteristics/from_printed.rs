use crate::cards;
use crate::effects;

pub fn from_printed(
    definition: &cards::CardDefinition,
    on_battlefield: bool,
) -> cards::Characteristics {
    let keywords: Vec<_> = definition.keywords().collect();
    let defining: Vec<effects::Layered> = keywords
        .iter()
        .flat_map(magic_vocabulary::logic::Keyword::abilities)
        .filter_map(|modification| match modification {
            effects::Modification::Characteristic(layered) => Some(layered),
            _ => None,
        })
        .collect();
    let mut keywords_before_spell_ability: usize = 0;
    for ability in &definition.text {
        match ability {
            magic_vocabulary::logic::Ability::Spell(_) => break,
            magic_vocabulary::logic::Ability::Static(
                magic_vocabulary::terms::StaticAbility::Keyword(_),
            ) => {
                keywords_before_spell_ability = keywords_before_spell_ability.saturating_add(1);
            }
            _ => {}
        }
    }
    let mana_value_from_front_face = definition.kind()
        == Some(magic_vocabulary::logic::DoubleFacedKind::Nonmodal)
        && definition.up() == magic_vocabulary::terms::Face::Back;
    let mut characteristics = cards::Characteristics {
        on_battlefield,
        name: definition.name.clone(),
        supertypes: definition.type_line.supertypes.clone(),
        mana_value: if mana_value_from_front_face {
            definition.front().cost.mana_value()
        } else {
            definition.cost.mana_value()
        },
        types: definition.type_line.types.clone(),
        subtypes: cards::Subtypes::from(definition.type_line.subtypes.clone()),
        colors: definition.colors(),
        power_toughness: definition.power_toughness,
        loyalty: definition.loyalty,
        keywords,
        triggered_abilities: definition.triggered_abilities().collect(),
        activated_abilities: definition.activated_abilities().cloned().collect(),
        continuous_abilities: definition.continuous_abilities().cloned().collect(),
        any_time_abilities: Vec::new(),
        state_based_abilities: Vec::new(),
        turn_based_abilities: Vec::new(),
        sector_choices: Vec::new(),
        bandings: Vec::new(),
        replacement_abilities: definition.replacement_abilities().cloned().collect(),
        spell_ability: definition.spell_ability().cloned(),
        keywords_before_spell_ability,
        controller: None,
    };
    for layered in defining {
        characteristics = characteristics.with_layered(&layered);
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::cost;
    use crate::pt;

    use super::from_printed;

    #[test]
    fn test_usage() {
        let bears = cards::creature("Grizzly Bears", cost![1, G], pt!(2, 2));
        let characteristics = from_printed(&bears, true);
        assert!(characteristics.on_battlefield);
        assert_eq!(characteristics.types, vec![cards::CardType::Creature]);
        assert_eq!(characteristics.subtypes, cards::Subtypes::EMPTY);
        assert_eq!(characteristics.colors, vec![cards::Color::Green]);
        assert_eq!(characteristics.power_toughness, Some(pt!(2, 2)));
    }
}

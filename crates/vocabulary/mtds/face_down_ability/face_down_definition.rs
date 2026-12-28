use crate::logic;
use crate::terms;

pub fn face_down_definition(ability: &terms::FaceDownAbility) -> logic::CardDefinition {
    logic::CardDefinition::Single(logic::CardFace {
        name: terms::CardName(String::new()),
        cost: logic::Mana::default(),
        stated_colors: ability.listed.colors.clone(),
        type_line: logic::TypeLine {
            supertypes: Vec::new(),
            types: ability.listed.listed_types(),
            subtypes: ability.listed.subtypes.clone(),
        },
        power_toughness: Some(ability.listed.listed_pt()),
        loyalty: None,
        lit_up: Vec::new(),
        text: ability.listed.keywords.iter().cloned().map(logic::Ability::from).collect(),
        added_keywords: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::face_down_definition;

    #[test]
    fn test_usage() {
        let ability = terms::FaceDownAbility {
            id: terms::KeywordId("702.37a/morph"),
            cast_cost: cost![3],
            turn_up_cost: cost![2],
            turn_up_cause: terms::EventId("702.37a/morph"),
            listed: terms::FaceDownCharacteristics::default(),
        };
        let face_down = face_down_definition(&ability);
        assert!(face_down.name.is_empty(), "702.37a: no name");
        assert_eq!(
            face_down.cost,
            logic::Mana::default(),
            "702.37a: no mana cost"
        );
        assert_eq!(face_down.type_line.types, vec![terms::CardType::Creature]);
        assert_eq!(
            face_down.power_toughness,
            Some(terms::PowerToughness {
                power: 2,
                toughness: 2
            })
        );
        assert!(face_down.text.is_empty(), "702.37a: no text");
    }
}

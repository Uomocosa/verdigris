use crate::cards;

pub fn with_face_down(
    mut characteristics: cards::Characteristics,
    face_down: Option<&cards::FaceDown>,
) -> cards::Characteristics {
    let Some(face_down) = face_down else {
        return characteristics;
    };
    let listed = &face_down.listed;
    characteristics.name = String::new().into();
    characteristics.supertypes.clear();
    characteristics.mana_value = 0;
    characteristics.types = listed.listed_types();
    characteristics.subtypes = cards::Subtypes::from(listed.subtypes.clone());
    characteristics.colors.clone_from(&listed.colors);
    characteristics.power_toughness = Some(listed.listed_pt());
    characteristics.keywords.clone_from(&listed.keywords);
    characteristics.triggered_abilities.clear();
    characteristics.activated_abilities.clear();
    characteristics.continuous_abilities.clear();
    characteristics.replacement_abilities.clear();
    characteristics.spell_ability = None;
    characteristics
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::CYBERMAN;

    use crate::cards;
    use crate::cost;
    use crate::keywords;
    use crate::pt;
    use crate::testing;

    use super::with_face_down;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let from_printed = cards::Characteristics::from_printed(&bears, true);
        assert_eq!(with_face_down(from_printed.clone(), None), from_printed);
        let plain = with_face_down(from_printed.clone(), Some(&cards::FaceDown::default()));
        assert_eq!(
            plain.types,
            vec![cards::CardType::Creature],
            "708.2a: a creature"
        );
        assert_eq!(plain.power_toughness, Some(pt!(2, 2)), "708.2a: 2/2");
        assert_eq!(
            plain.subtypes,
            cards::Subtypes::EMPTY,
            "708.2a: no subtypes"
        );
        assert!(plain.name.is_empty(), "708.2a: no name");
        assert!(plain.supertypes.is_empty(), "708.2a: no supertype");
        assert_eq!(plain.mana_value, 0, "708.2a: no mana cost");
        assert!(plain.colors.is_empty(), "708.2a: no colour");
        assert!(
            plain.keywords.is_empty() && plain.triggered_abilities.is_empty(),
            "708.2a: no text"
        );
        let has_any_ability = |characteristics: &cards::Characteristics| {
            !characteristics.triggered_abilities.is_empty()
                || !characteristics.activated_abilities.is_empty()
                || !characteristics.continuous_abilities.is_empty()
                || !characteristics.replacement_abilities.is_empty()
                || characteristics.spell_ability.is_some()
        };
        for printed in [
            cards::Characteristics::from_printed(&(testing::HATEFLAYER.definition)(), true),
            cards::Characteristics::from_printed(&(testing::ALWAYS_WATCHING.definition)(), true),
            cards::Characteristics::from_printed(&(testing::FELIDAR_SOVEREIGN.definition)(), true),
            cards::Characteristics::from_printed(&(testing::LIGHTNING_BOLT.definition)(), true),
        ] {
            assert!(has_any_ability(&printed), "setup: printed abilities");
            assert!(
                !has_any_ability(&with_face_down(printed, Some(&cards::FaceDown::default()))),
                "708.2: no text"
            );
        }
        let seeded = from_printed.clone().with_ability(&magic_vocabulary::logic::Ability::from(
            magic_vocabulary::card_text::statics::enter_tapped(),
        ));
        assert_eq!(
            seeded.replacement_abilities.len(),
            1,
            "setup: seeded replacement"
        );
        assert!(
            !has_any_ability(&with_face_down(seeded, Some(&cards::FaceDown::default()))),
            "708.2: no text, replacement cleared"
        );

        let listed = cards::FaceDown::new(
            cards::FaceDownCharacteristics::default()
                .artifact()
                .subtype(CYBERMAN)
                .keyword(keywords::ward(cost![2]))
                .pt(pt!(2, 2)),
        );
        let cyberman = with_face_down(from_printed, Some(&listed));
        assert_eq!(
            cyberman.types,
            vec![cards::CardType::Creature, cards::CardType::Artifact]
        );
        assert_eq!(cyberman.subtypes.listed, vec![CYBERMAN]);
        assert!(cyberman.keywords.contains(&keywords::ward(cost![2])));
        let expanded = cyberman.with_keyword_abilities();
        assert_eq!(
            expanded.triggered_abilities.len(),
            1,
            "708.2: listed ward expands"
        );
        assert!(
            plain.with_keyword_abilities().triggered_abilities.is_empty(),
            "708.2: no listed keyword, nothing expands"
        );
    }
}

use crate::cards;
use crate::effects;

pub fn with_layered(
    mut characteristics: cards::Characteristics,
    modification: &effects::Layered,
) -> cards::Characteristics {
    match modification {
        effects::Layered::BecomeColor(colors) => characteristics.colors.clone_from(colors),
        effects::Layered::BecomeEveryCreatureType => {
            characteristics.subtypes.is_every_creature_type = true;
        }
        effects::Layered::GainKeyword(keyword) => {
            if !characteristics.keywords.contains(keyword) {
                characteristics.keywords.push(keyword.clone());
            }
        }
        effects::Layered::LoseKeyword(keyword) => {
            characteristics.keywords.retain(|kept| kept != keyword);
        }
        effects::Layered::LoseTypes(lost) => {
            characteristics.types.retain(|held| !lost.contains(held));
            if lost.contains(&cards::CardType::Creature) {
                characteristics
                    .subtypes
                    .listed
                    .retain(|subtype| !vocabulary::CREATURE_TYPES.contains(subtype));
                characteristics.subtypes.is_every_creature_type = false;
            }
        }
        effects::Layered::GainControl(player) => characteristics.controller = Some(*player),
        effects::Layered::BecomeTypes {
            types,
            subtypes,
            retention,
        } => {
            if *retention == vocabulary::terms::BecomeTypesRetention::ReplaceCreatureSubtypes {
                characteristics
                    .subtypes
                    .listed
                    .retain(|subtype| !vocabulary::CREATURE_TYPES.contains(subtype));
                characteristics.subtypes.is_every_creature_type = false;
            }
            for card_type in types {
                if !characteristics.types.contains(card_type) {
                    characteristics.types.push(*card_type);
                }
            }
            for subtype in subtypes {
                if !characteristics.subtypes.listed.contains(subtype) {
                    characteristics.subtypes.listed.push(*subtype);
                }
            }
        }
        effects::Layered::SetPowerToughness { power, toughness } => {
            characteristics.power_toughness = Some(cards::PowerToughness {
                power: *power,
                toughness: *toughness,
            });
        }
        effects::Layered::ModifyPT { power, toughness } => {
            characteristics.power_toughness =
                characteristics.power_toughness.map(|base| cards::PowerToughness {
                    power: base.power.saturating_add(*power),
                    toughness: base.toughness.saturating_add(*toughness),
                });
        }
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::effects;
    use crate::players;
    use crate::pt;
    use crate::testing;

    use super::with_layered;

    #[test]
    fn test_usage() {
        let bears = (testing::GRIZZLY_BEARS.definition)();
        let characteristics = cards::Characteristics::from_printed(&bears, true);
        let recoloured = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeColor(vec![cards::Color::Blue]),
        );
        assert_eq!(recoloured.colors, vec![cards::Color::Blue]);
        assert_eq!(recoloured.power_toughness, Some(pt!(2, 2)));
        let controller = players::PlayerId(bevy::prelude::Entity::PLACEHOLDER);
        let stolen = with_layered(recoloured, &effects::Layered::GainControl(controller));
        assert_eq!(stolen.controller, Some(controller));
        assert!(
            with_layered(
                characteristics.clone(),
                &effects::Layered::BecomeEveryCreatureType
            )
            .subtypes
            .is_every_creature_type
        );
        let retained = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeTypes {
                types: vec![cards::CardType::Artifact, cards::CardType::Creature],
                subtypes: Vec::new(),
                retention: vocabulary::terms::BecomeTypesRetention::RetainAll,
            },
        );
        assert_eq!(
            retained.types,
            vec![cards::CardType::Creature, cards::CardType::Artifact]
        );
        assert!(retained.subtypes.contains(vocabulary::BEAR));
        let replaced = with_layered(
            characteristics.clone(),
            &effects::Layered::BecomeTypes {
                types: vec![cards::CardType::Creature],
                subtypes: vec![vocabulary::prelude::ELEMENTAL],
                retention: vocabulary::terms::BecomeTypesRetention::ReplaceCreatureSubtypes,
            },
        );
        assert!(!replaced.subtypes.contains(vocabulary::BEAR));
        assert!(replaced.subtypes.contains(vocabulary::prelude::ELEMENTAL));
        let based = with_layered(
            characteristics,
            &effects::Layered::SetPowerToughness {
                power: 0,
                toughness: 0,
            },
        );
        assert_eq!(based.power_toughness, Some(pt!(0, 0)));
    }
}

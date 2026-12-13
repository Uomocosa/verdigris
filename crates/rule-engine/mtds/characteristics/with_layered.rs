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
        effects::Layered::GainControl(player) => characteristics.controller = Some(*player),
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
            with_layered(characteristics, &effects::Layered::BecomeEveryCreatureType)
                .subtypes
                .is_every_creature_type
        );
    }
}

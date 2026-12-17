use bevy::prelude::{Entity, Query, With};

use crate::BATTLEFIELD;
use crate::cards;
use crate::events;
use crate::rules;
use crate::rust;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("704.5m/aura-illegal");

/// 704.5m If an Aura is attached to an illegal object or player, or is not attached to an object or
/// player, that Aura is put into its owner’s graveyard.
pub fn r704_5m_aura_illegal(
    mut burials: zones::MoveAnnouncer,
    auras: Query<(Entity, &cards::Enchanting, &cards::CardDefinition), With<cards::OnBattlefield>>,
    enchanted_zones: Query<&zones::InZone>,
    moved: Query<(), With<zones::LeftZone>>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for (aura, enchanted, definition) in auras.iter() {
        if !definition.type_line.subtypes.contains(&vocabulary::AURA) {
            continue;
        }
        let attachment = events::Attach {
            object: aura,
            target: **enchanted,
            cause: CAUSE,
        };
        if let Ok(enchanted_zone) = enchanted_zones.get(**enchanted) {
            if zones.contains(BATTLEFIELD, **enchanted_zone)
                && rust::Evaluator::legal(&answers, &attachment)
            {
                continue;
            }
        } else if !moved.contains(**enchanted) {
            continue;
        }
        burials.to_graveyard(aura, CAUSE);
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn aura_goes_to_the_graveyard_when_its_creature_dies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HOLY_STRENGTH]).mana_pool(mana![W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(strength).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(strength).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    #[ignore = "needs a fixture that grants protection from black to an already-enchanted creature: 702.16b refuses a black Aura spell that targets White Knight, so no player action reaches this state"]
    fn a_black_aura_on_a_creature_with_protection_from_black_is_buried() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DEAD_WEIGHT]).mana_pool(mana![B]),
            P2.battlefield([WHITE_KNIGHT]),
        ]);
        let [dead_weight] = game.player(p1).cards_in(HAND).exactly::<1>(DEAD_WEIGHT)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;

        game.play([
            p1.cast(dead_weight).targeting(knight).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(knight).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(dead_weight).to(GRAVEYARD).of(p1));
        Ok(())
    }
}

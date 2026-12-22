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
///
/// # Notes
///
/// A phased-out Aura or host is skipped: 702.26g has the Aura phased out with its host, treated
/// as though it does not exist (702.26b), so it is not buried while phased out.
pub fn r704_5m_aura_illegal(
    mut burials: zones::MoveAnnouncer,
    auras: Query<(Entity, &cards::Enchanting, &cards::CardDefinition), With<cards::OnBattlefield>>,
    enchanted_zones: Query<&zones::InZone>,
    moved: Query<(), With<zones::LeftZone>>,
    phased_out: Query<(), With<cards::PhasedOut>>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for (aura, enchanted, definition) in auras.iter() {
        if phased_out.contains(aura) || phased_out.contains(**enchanted) {
            continue;
        }
        if !answers.characteristics(aura, false).subtypes.contains(vocabulary::AURA) {
            continue;
        }
        let attachment = events::Attach {
            object: aura,
            target: **enchanted,
            cause: CAUSE,
        };
        let enchant_matches = definition.enchant().is_none_or(|filter| {
            let context = events::AbilityContext {
                spell_or_ability: aura,
            };
            answers.eval(&filter, &context, Some(**enchanted))
        });
        if let Ok(enchanted_zone) = enchanted_zones.get(**enchanted) {
            if zones.contains(BATTLEFIELD, **enchanted_zone)
                && enchant_matches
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
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};
    use vocabulary::terms;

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
    #[ignore = "known bug: a bestowed Aura whose creature dies is put into its owner's graveyard like any Aura instead of ceasing to be bestowed, becoming unattached and staying on the battlefield as a creature; expected: 702.103f (an exception to 704.5m); fix: in this system, skip a still-bestowed Aura, remove Bestowed and Enchanting, and keep it on the battlefield (the next job, ceasing to be bestowed)"]
    fn bestowed_aura_whose_creature_dies_stays_as_a_creature() -> TestResult {
        let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NYXBORN_WOLF]).mana_pool(mana![4, G]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert_eq!(
            game.get::<cards::Enchanting>(wolf).map(|enchanting| enchanting.0),
            Some(*bears),
            "setup: the bestowed wolf is attached to the bears"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));

        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert!(
            !game.has::<cards::Bestowed>(wolf),
            "702.103f: it ceased to be bestowed when it became unattached"
        );
        assert!(
            game.has::<cards::Creature>(wolf),
            "702.103f: it stays as a creature"
        );
        assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
        Ok(())
    }

    #[test]
    fn an_enchant_creature_aura_on_a_permanent_that_stops_being_a_creature_goes_to_the_graveyard()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS])
                .hand([HOLY_STRENGTH])
                .mana_pool(mana![W, R]),
            P2,
        ]);
        let [rabbit_battery] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;

        game.play([
            p1.cast(strength).targeting(rabbit_battery).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [strength_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HOLY_STRENGTH)?;
        assert_eq!(
            game.get::<cards::Enchanting>(strength_on_battlefield),
            Some(cards::Enchanting(*rabbit_battery))
        );

        game.play([
            p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
                .targeting(bears),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(!game.has::<cards::Creature>(rabbit_battery));
        assert!(
            game.moved(strength).to(GRAVEYARD).of(p1),
            "704.5m: an Aura attached to an illegal object is put into its owner's graveyard"
        );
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

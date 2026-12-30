use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms;

/// 401.4. If an effect puts two or more cards in a specific position in a library at the same
/// time, the owner of those cards may arrange them in any order. That library’s owner doesn’t
/// reveal the order in which the cards go into the library.
///
/// # Notes
///
/// A put “on the bottom” (702.75a) moves each object into the library, which appends it at the
/// bottom; a put “on top” (Time Ebb) moves each object with the top position, and the move
/// puts it first in the library. With `random_order` the objects are shuffled first with the
/// seeded `GameRng` (701.24a: “randomize the cards within it so that no player knows their
/// order”), the one shuffling function shared with the 701.24 shuffle rule and cascade
/// (702.85a). An object already in the library is moved within it, so it leaves its place and
/// is appended like the rest. Who arranged the order — the owner under 401.4, or random under
/// 702.75a — is the put’s own `random_order` mark, not this rule’s choice.
///
/// The owner’s arrangement of two or more cards put in a specific position at the same time
/// (401.4) is not modelled: several cards are put in the order the effect names them, as a put
/// on the bottom has always been. Shuffle-into-library (701.24c, Deglamer) is the existing
/// move followed by the existing shuffle of that library, so the library is shuffled even
/// when 903.9b puts a commander into the command zone instead; its tests are here. Each
/// object goes to its own owner's library (400.3), never all to the putter's or the first
/// object's owner's library.
pub fn r401_4_put_in_library(
    mut puts: MessageReader<Resolve<events::PutInLibrary>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_puts: MessageWriter<Did<events::PutInLibrary>>,
    mut rng: ResMut<rules::GameRng>,
    lookup: zones::ZoneLookup,
    owners: Query<&cards::Owner>,
    in_zones: Query<&zones::InZone>,
    left: zones::LeftZoneLookup,
) {
    for put in puts.read() {
        let put = (**put).clone();
        let mut objects: Vec<Entity> = put.objects.iter().map(|card| left.current(*card)).collect();
        if put.random_order {
            rng.shuffle(&mut objects);
        }
        bevy::log::trace!(
            target: "verdigris::401.4",
            player = ?put.player,
            source = ?put.source,
            random_order = put.random_order,
            position = ?put.position,
            objects = ?objects,
            "401.4: put the cards in their position in the library"
        );
        let ordered: Vec<&Entity> = match put.position {
            terms::LibraryPosition::Top => objects.iter().rev().collect(),
            terms::LibraryPosition::Bottom => objects.iter().collect(),
        };
        for object in ordered {
            let owner = owners.get(*object).map_or(put.player, |owner| **owner);
            if let Some(library) = lookup.find(zones::ZoneName::from(put.zone), Some(owner))
                && let Ok(from) = in_zones.get(*object)
            {
                moves.write(Attempt(events::MoveToZone {
                    exiled_by: None,
                    object: *object,
                    to: library,
                    from: Some(**from),
                    cause: put.cause,
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    enters_face: None,
                    library_position: Some(put.position),
                    then: None,
                }));
            }
        }
        did_puts.write(Did(events::PutInLibrary { objects, ..put }));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::EXILE;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::Resolve;
    use crate::YOU;
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    #[test]
    fn a_random_order_put_on_the_bottom_shuffles_the_rest_below_the_unlooked_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                MOUNTAIN,
                FOREST,
                ISLAND,
            ]),
            P2,
        ]);
        let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
        for _ in 0..100 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        game.play([p1.choose([bolt])])?;
        game.tick();

        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let names: Vec<String> = remaining
            .iter()
            .map(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .map_or_default(|definition| definition.name.as_str().to_owned())
            })
            .collect();
        assert_eq!(
            names,
            ["Island", "Mountain", "Forest", "Grizzly Bears"],
            "401.4/702.75a: seed 7 shuffles the rest to Mountain, Forest, Bears under Island"
        );
        Ok(())
    }

    #[test]
    fn each_card_goes_to_its_owners_library_when_several_are_put_together() -> TestResult {
        use magic_vocabulary::terms;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.exile([GRIZZLY_BEARS]).library([MOUNTAIN]),
            P2.exile([LIGHTNING_BOLT]).library([FOREST]),
        ]);
        let [bears] = game.player(p1).cards_in(EXILE).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;

        game.app.world_mut().write_message(Resolve(events::PutInLibrary {
            player: p1.id,
            cause: terms::EventId("401.4/put-in-library"),
            source: *bears,
            zone: LIBRARY.of(YOU).into(),
            objects: vec![*bears, *bolt],
            random_order: false,
            position: terms::LibraryPosition::Bottom,
        }));
        game.tick();
        game.tick();
        game.tick();

        assert!(
            game.moved(bears).to(LIBRARY).of(p1),
            "400.3: p1's card goes to p1's library"
        );
        assert!(
            game.moved(bolt).to(LIBRARY).of(p2),
            "400.3: p2's card goes to p2's library, not the putter's"
        );
        Ok(())
    }

    #[test]
    fn time_ebb_puts_the_creature_on_top_of_its_owners_library() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TIME_EBB]).mana_pool(mana![2, U]),
            P2.battlefield([GRIZZLY_BEARS]).library([MOUNTAIN, FOREST]),
        ]);
        let [ebb] = game.player(p1).cards_in(HAND).exactly::<1>(TIME_EBB)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(ebb).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(
            game.moved(bears).to(LIBRARY).of(p2),
            "Time Ebb: put target creature on top of its owner's library, not the caster's"
        );
        let library = game.zone_entity(p2, LIBRARY).expect("p2 library");
        let contents = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let names: Vec<String> = contents
            .iter()
            .map(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .map_or_default(|definition| definition.name.as_str().to_owned())
            })
            .collect();
        assert_eq!(
            names,
            ["Grizzly Bears", "Mountain", "Forest"],
            "401.4: the creature is the top card, its owner's next draw"
        );
        Ok(())
    }

    #[test]
    fn deglamer_shuffles_the_permanent_into_its_owners_library() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DEGLAMER]).mana_pool(mana![1, G]),
            P2.battlefield([DARKSTEEL_MYR]).library([MOUNTAIN, FOREST]),
        ]);
        let [deglamer] = game.player(p1).cards_in(HAND).exactly::<1>(DEGLAMER)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;

        game.play([
            p1.cast(deglamer).targeting(myr).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(
            game.moved(myr).to(LIBRARY).of(p2),
            "Deglamer: its owner shuffles it into their library"
        );
        assert!(
            game.did_rows::<events::Shuffle>()
                .iter()
                .any(|row| row.arg == *events::Shuffle::PLAYER
                    && row.value == frogmyr::Value::Entity((*p2.id).to_bits())),
            "701.24c: Did<Shuffle> is there for the owner"
        );
        Ok(())
    }

    #[test]
    fn a_commander_shuffled_into_the_library_goes_to_the_command_zone_and_the_library_is_still_shuffled()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([DARKSTEEL_MYR]).hand([DEGLAMER]).mana_pool(mana![4, G]),
            P2,
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(DARKSTEEL_MYR)?;
        let [deglamer] = game.player(p1).cards_in(HAND).exactly::<1>(DEGLAMER)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.cast(deglamer).targeting(commander).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
            panic!("903.9b: the owner's may is asked before the commander moves");
        };
        assert_eq!(
            choice.player, p1.id,
            "903.9b: its owner may put it into the command zone"
        );
        game.play([p1.choose_replacement(0)])?;

        assert!(
            game.player(p1).cards_in(COMMAND_ZONE).has(DARKSTEEL_MYR),
            "903.9b: a commander shuffled into its owner's library may go to the command zone instead"
        );
        assert!(
            !game.moved(commander).to(LIBRARY).of(p1),
            "701.24c: the card itself went to the command zone, not the library"
        );
        assert!(
            game.did_rows::<events::Shuffle>()
                .iter()
                .any(|row| row.arg == *events::Shuffle::PLAYER
                    && row.value == frogmyr::Value::Entity((*p1.id).to_bits())),
            "701.24c: that library is shuffled even if an effect causes all of those objects to be moved to another zone"
        );
        Ok(())
    }
}

use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::events;
use crate::rules;
use crate::zones;

/// 401.4. If an effect puts two or more cards in a specific position in a library at the same
/// time, the owner of those cards may arrange them in any order. That library’s owner doesn’t
/// reveal the order in which the cards go into the library.
///
/// # Notes
///
/// A put “on the bottom” (702.75a) moves each object into the library, which appends it at the
/// bottom; with `random_order` the objects are shuffled first with the seeded `GameRng`
/// (701.24a: “randomize the cards within it so that no player knows their order”), the one
/// shuffling function shared with the 701.24 shuffle rule and cascade (702.85a). An object
/// already in the library is moved within it, so it leaves its place and is appended like the
/// rest. Who arranged the order — the owner under 401.4, or random under 702.75a — is the
/// put’s own `random_order` mark, not this rule’s choice.
pub fn r401_4_put_on_bottom(
    mut puts: MessageReader<Resolve<events::PutOnBottom>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_puts: MessageWriter<Did<events::PutOnBottom>>,
    mut rng: ResMut<rules::GameRng>,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
) {
    for put in puts.read() {
        let put = (**put).clone();
        let mut objects: Vec<Entity> =
            put.objects.iter().map(|card| current(&left_zone, *card)).collect();
        if put.random_order {
            rng.shuffle(&mut objects);
        }
        bevy::log::trace!(
            target: "verdigris::401.4",
            player = ?put.player,
            source = ?put.source,
            random_order = put.random_order,
            objects = ?objects,
            "401.4: put the cards on the bottom of the library"
        );
        if let Some(library) = lookup.find(zones::ZoneName::from(put.zone), Some(put.player)) {
            for object in &objects {
                if let Ok(from) = in_zones.get(*object) {
                    moves.write(Attempt(events::MoveToZone {
                        exiled_by: None,
                        object: *object,
                        to: library,
                        from: Some(**from),
                        cause: put.cause,
                        counters: Vec::new(),
                        is_entering_tapped: false,
                        enters_face: None,
                        then: None,
                    }));
                }
            }
        }
        did_puts.write(Did(events::PutOnBottom { objects, ..put }));
    }
}

fn current(left_zone: &Query<&zones::LeftZone>, mut card: Entity) -> Entity {
    while let Ok(next) = left_zone.get(card) {
        card = **next;
    }
    card
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::HAND;
    use crate::LIBRARY;
    use crate::cards;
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
}

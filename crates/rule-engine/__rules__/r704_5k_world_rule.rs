use bevy::prelude::{Entity, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::StateBasedActionsPerformed;
use crate::cards;
use crate::events;
use crate::rules;

const CAUSE: rules::EventId = rules::EventId("704.5k/world-rule");

/// 704.5k If two or more permanents have the supertype world, all except the one that has had the
/// world supertype for the shortest amount of time are put into their owners’ graveyards. In the
/// event of a tie for the shortest amount of time, all are put into their owners’ graveyards. This
/// is called the “world rule.”
///
/// # See also
///
/// 205.4f Any permanent with the supertype “world” is subject to the state-based action for world
/// permanents, also called the “world rule” (see rule 704.5k).
///
/// # Notes
///
/// No effect grants or removes the world supertype, so the time a permanent has had the supertype
/// is the time it entered the battlefield. An effect that grants world later would need its own
/// timestamp.
///
/// 801.12. The “world rule” (see rule 704.5k) applies to a permanent only if other world permanents
/// are within its controller’s range of influence. The engine has no range of influence yet, so
/// this variant rule is not applied.
pub fn r704_5k_world_rule(
    mut burials: MessageWriter<Attempt<events::PutIntoGraveyard>>,
    mut performed: ResMut<StateBasedActionsPerformed>,
    permanents: Query<
        (Entity, &cards::CardDefinition, Option<&cards::WorldSince>),
        With<cards::OnBattlefield>,
    >,
) {
    let world_permanents: Vec<(Entity, Option<u64>)> = permanents
        .iter()
        .filter(|(_, definition, _)| {
            definition.type_line.supertypes.contains(&cards::Supertype::World)
        })
        .map(|(entity, _, world_since)| (entity, world_since.map(|since| **since)))
        .collect();
    if world_permanents.len() < 2 {
        return;
    }
    let shortest_lived_world_since = world_permanents.iter().filter_map(|(_, since)| *since).max();
    let tied_for_shortest =
        world_permanents.iter().filter(|(_, since)| *since == shortest_lived_world_since).count();
    let burials_to_perform: Vec<events::PutIntoGraveyard> = world_permanents
        .into_iter()
        .filter(|(_, since)| {
            shortest_lived_world_since.is_none()
                || tied_for_shortest > 1
                || *since != shortest_lived_world_since
        })
        .map(|(object, _)| events::PutIntoGraveyard {
            object,
            cause: CAUSE,
        })
        .collect();
    if !burials_to_perform.is_empty() {
        **performed = true;
    }
    burials.write_batch(burials_to_perform.into_iter().map(Attempt));
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn two_world_permanents_entering_together_are_both_buried() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.battlefield([CONCORDANT_CROSSROADS, CONCORDANT_CROSSROADS]),
            P2,
        ]);
        let [crossroads_1, crossroads_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(CONCORDANT_CROSSROADS)?;

        game.play([p1.pass_priority()])?;

        assert!(game.moved(crossroads_1).to(GRAVEYARD).of(p1));
        assert!(game.moved(crossroads_2).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn the_newer_world_permanent_survives_and_the_older_one_is_buried() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CONCORDANT_CROSSROADS])
                .hand([CONCORDANT_CROSSROADS])
                .mana_pool(mana![G]),
            P2,
        ]);
        let [crossroads_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCORDANT_CROSSROADS)?;
        let [crossroads_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(CONCORDANT_CROSSROADS)?;

        game.play([
            p1.cast(crossroads_in_hand).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(crossroads_on_battlefield).to(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
        Ok(())
    }
}

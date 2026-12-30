use bevy::prelude::{Commands, Entity};

use crate::BATTLEFIELD;
use crate::STACK;
use crate::cards;
use crate::counters;
use crate::events;
use crate::zones;
use magic_vocabulary::terms;

pub fn enter_battlefield(
    lookup: &zones::ZoneLookup,
    commands: &mut Commands,
    event: &events::MoveToZone,
    definition: &cards::CardDefinition,
    owner: cards::Owner,
    controller: cards::Controller,
    token: Option<cards::Token>,
    enchanting: Option<cards::Enchanting>,
    battlefield: Entity,
    world_since: cards::WorldSince,
) -> Entity {
    debug_assert!(lookup.contains(BATTLEFIELD, battlefield));
    let from_stack = event.from.is_some_and(|from| lookup.contains(STACK, from));
    let entered = if token.is_some() {
        event.object
    } else {
        zones::move_object(
            commands,
            event.object,
            definition.clone(),
            owner,
            None,
            battlefield,
        )
    };
    let face = match event.enters_face {
        Some(face) => face,
        None if from_stack => definition.up(),
        None => terms::Face::Front,
    };
    if token.is_none() && (from_stack || event.enters_face.is_some()) {
        bevy::log::trace!(
            target: "verdigris::712.13",
            entered = ?entered,
            face = ?definition.up(),
            enters_face = ?event.enters_face,
            "entering permanent has the move's face (712.13/712.14a)"
        );
        let mut entered_definition = definition.clone();
        entered_definition.set_up(face);
        commands.entity(entered).insert(entered_definition);
    }
    commands.entity(entered).insert((
        zones::InZone(battlefield),
        controller,
        cards::EnteredUnder(*controller),
        cards::SummoningSick,
        world_since,
    ));
    if let Some(enchanting) = enchanting {
        commands.entity(entered).insert(enchanting);
    }
    if event.is_entering_tapped {
        commands.entity(entered).insert(cards::Tapped);
    } else {
        commands.entity(entered).remove::<cards::Tapped>();
    }
    let fixed = |amount: &terms::CounterAmount| -> u32 {
        match &amount.count {
            terms::Amount::Fixed(count) => *count,
            terms::Amount::SignedFixed(count) => u32::try_from(*count).unwrap_or_default(),
            terms::Amount::FromArg(_)
            | terms::Amount::Characteristic(_)
            | terms::Amount::Count(_)
            | terms::Amount::Minus(..)
            | terms::Amount::Times(..)
            | terms::Amount::PaidAdditionalCost { .. }
            | terms::Amount::EnteringChoiceCount { .. }
            | terms::Amount::TappedCreaturePower
            | terms::Amount::Counters { .. }
            | terms::Amount::ColorsOfManaSpent
            | terms::Amount::HappenedCount { .. }
            | terms::Amount::ChosenAsEntersCount
            | terms::Amount::ChosenVariable(_)
            | terms::Amount::PhyrexianLifePaid
            | terms::Amount::LifeLostByPreviousEffect
            | terms::Amount::OfPlayer(_)
            | terms::Amount::EnteringCounters(_) => 0,
        }
    };
    let mut held = counters::Counters::default();
    for amount in &event.counters {
        let count = fixed(amount);
        if count > 0 {
            held.add(amount.kind, count);
        }
    }
    if held.is_empty() {
        commands.entity(entered).remove::<counters::Counters>();
    } else {
        commands.entity(entered).insert(held);
    }
    entered
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Commands;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::STACK;
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;
    use magic_vocabulary::terms;

    use super::enter_battlefield;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([SPIKE_FEEDER]), P2]);
        let [feeder] = game.player(p1).cards_in(HAND).exactly::<1>(SPIKE_FEEDER)?;
        let object = *feeder;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let definition = game.get::<cards::CardDefinition>(object).unwrap();
        let owner = game.get::<cards::Owner>(object).unwrap();
        let controller = cards::Controller(p1.id);
        let event = events::MoveToZone {
            exiled_by: None,
            object,
            to: battlefield,
            from: Some(game.zone_entity(p1, HAND).unwrap()),
            cause: rules::EventId("test/enter-battlefield"),
            counters: vec![2 * PLUS_ONE_PLUS_ONE],
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        let entered = game
            .app
            .world_mut()
            .run_system_once(move |mut commands: Commands, lookup: zones::ZoneLookup| {
                enter_battlefield(
                    &lookup,
                    &mut commands,
                    &event,
                    &definition,
                    owner,
                    controller,
                    None,
                    None,
                    battlefield,
                    cards::WorldSince(0),
                )
            })
            .unwrap();
        let held = game.get::<counters::Counters>(entered).unwrap();
        assert_eq!(held.get(PLUS_ONE_PLUS_ONE), 2);
        assert_eq!(
            game.get::<cards::EnteredUnder>(entered),
            Some(cards::EnteredUnder(p1.id))
        );
        assert!(game.moved(feeder).to(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn entering_keeps_the_stack_face_and_defaults_to_front_from_another_zone() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.hand([LUDEVICS_TEST_SUBJECT, LUDEVICS_TEST_SUBJECT]), P2]);
        let [from_stack, from_hand] =
            game.player(p1).cards_in(HAND).exactly::<2>(LUDEVICS_TEST_SUBJECT)?;
        let battlefield = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let cases = [
            (
                from_stack,
                game.zone_entity(p1, STACK).unwrap(),
                terms::Face::Back,
            ),
            (
                from_hand,
                game.zone_entity(p1, HAND).unwrap(),
                terms::Face::Front,
            ),
        ];
        for (object, from, expected) in cases {
            let object = *object;
            let mut definition = game.get::<cards::CardDefinition>(object).unwrap();
            definition.set_up(terms::Face::Back);
            let owner = game.get::<cards::Owner>(object).unwrap();
            let event = events::MoveToZone {
                exiled_by: None,
                object,
                to: battlefield,
                from: Some(from),
                cause: rules::EventId("test/enter-battlefield-face"),
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                library_position: None,
                then: None,
            };
            let entered = game
                .app
                .world_mut()
                .run_system_once(move |mut commands: Commands, lookup: zones::ZoneLookup| {
                    enter_battlefield(
                        &lookup,
                        &mut commands,
                        &event,
                        &definition,
                        owner,
                        cards::Controller(p1.id),
                        None,
                        None,
                        battlefield,
                        cards::WorldSince(0),
                    )
                })
                .unwrap();
            assert_eq!(
                game.get::<cards::CardDefinition>(entered).unwrap().up(),
                expected,
                "712.13 keeps the stack face; 712.14 defaults to front from another zone"
            );
        }
        Ok(())
    }
}

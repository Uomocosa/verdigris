use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, Res, ResMut};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::YOU;
use crate::abilities;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use vocabulary::LOSE_LIFE;
use vocabulary::card_text;

/// 702.179d There is an inherent triggered ability associated with a player having 1 or more
/// speed. This ability has no source and is controlled by that player. That ability is “Whenever
/// one or more opponents lose life during your turn, if your speed is less than 4, your speed
/// increases by 1. This ability triggers only once each turn.”
///
/// # See also
///
/// 702.179c If a player has no speed and they are instructed to increase their speed by a certain
/// value, their speed becomes that value.
///
/// # Notes
///
/// “This ability has no source and is controlled by that player”: the player entity stands in
/// for the missing source, and the controller is passed explicitly when the ability is queued,
/// because a player entity has no `Controller` component to fall back on. “This ability
/// triggers only once each turn” is recorded when the ability triggers (603.2), so a trigger
/// that is countered or removed by 608.2a has still consumed this turn's triggering.
/// The performer does not cap speed at 4, because “your speed increases by 1” states no cap and
/// only the inherent trigger is limited by its “if your speed is less than 4” intervening-if.
pub fn r702_179d_speed_increases() -> ScheduleConfigs<ScheduleSystem> {
    (
        announce_speed_increases,
        Attempt::<events::IncreaseSpeed>::resolved_by(perform_increase_speed),
    )
        .chain()
}

fn speed_trigger() -> abilities::TriggeredAbility {
    abilities::TriggeredAbility {
        pair: None,
        event: card_text::player().provided(LOSE_LIFE).into(),
        intervening_if: Some(rules::speed().of(YOU).is(rules::less_than(4))),
        effect: YOU.increase_speed(1),
        functions_in: None,
    }
}

fn announce_speed_increases(
    mut losses: MessageReader<Did<events::LoseLife>>,
    mut queue: ResMut<stack::TriggerQueue>,
    mut commands: Commands,
    state: Res<turns::TurnState>,
    held_speeds: Query<&players::Speed>,
    answers: rules::Rules,
) {
    let state = state.into_inner();
    let active = state.turn.active;
    let turn_number = state.turn.number;
    let mut triggering: Vec<(players::PlayerId, u32, events::LoseLife)> = Vec::new();
    for loss in losses.read() {
        let loser = loss.player;
        let active_is_opponent_of_loser = loser != active;
        let held_speed = held_speeds.get(*active).ok().copied();
        let speed_ok = held_speed.is_some_and(|speed| {
            speed.value >= 1 && speed.value < 4 && speed.turn_of_last_trigger != turn_number
        });
        bevy::log::trace!(
            target: "verdigris::702.179d",
            ?loser,
            ?active,
            active_is_opponent_of_loser,
            speed_ok,
            "speed increase check"
        );
        if active_is_opponent_of_loser
            && speed_ok
            && !triggering.iter().any(|(player, ..)| *player == active)
            && let Some(speed) = held_speed
        {
            triggering.push((active, speed.value, (**loss).clone()));
        }
    }
    for (player, value, loss) in triggering {
        let queued_before = queue.len();
        queue.push_checked_with_controller(
            *player,
            Some(player),
            speed_trigger(),
            &answers,
            stack::TriggerEventArgs::from(&loss),
        );
        if queue.len() > queued_before {
            bevy::log::trace!(
                target: "verdigris::702.179d",
                player = ?player,
                turn_number,
                "speed trigger queued; once each turn recorded at trigger time"
            );
            commands.entity(*player).insert(players::Speed {
                value,
                turn_of_last_trigger: turn_number,
            });
        }
    }
}

fn perform_increase_speed(
    mut increases: MessageReader<Resolve<events::IncreaseSpeed>>,
    mut did: MessageWriter<Did<events::IncreaseSpeed>>,
    mut commands: Commands,
    mut speeds: Query<&mut players::Speed>,
) {
    for increase in increases.read() {
        let event = **increase;
        let current = speeds.get(*event.player).ok().copied();
        let next = current.map_or_else(
            || players::Speed {
                value: event.amount,
                turn_of_last_trigger: 0,
            },
            |speed| players::Speed {
                value: speed.value.saturating_add(event.amount),
                turn_of_last_trigger: speed.turn_of_last_trigger,
            },
        );
        bevy::log::trace!(
            target: "verdigris::702.179d",
            player = ?event.player,
            amount = event.amount,
            new_speed = next.value,
            "speed increased"
        );
        if let Ok(mut held) = speeds.get_mut(*event.player) {
            *held = next;
        } else {
            commands.entity(*event.player).insert(next);
        }
        did.write(Did(event));
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::MAIN_1;
    use crate::keywords;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::*;

    #[test]
    fn an_opponent_losing_life_on_your_turn_increases_speed_once_per_turn() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([BURNOUT_BASHTRONAUT])
                .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
                .mana_pool(mana![R, R]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P3,
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        let [p2_bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([
            p1.cast(bolt_1).targeting(p2),
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1),
            "speed is unchanged while the speed trigger is on the stack"
        );
        assert_eq!(game.trigger_sources(), [*p1.id]);

        game.play([p1.cast(bolt_2).targeting(p3)])?;
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1),
            "a second opponent losing life did not queue a second speed trigger"
        );
        assert_eq!(game.trigger_sources(), [*p1.id]);
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(2)
        );

        game.play([p1.end_turn()])?;
        game.play([p2.cast(p2_bolt).targeting(p3)])?;
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(2)
        );
        assert_eq!(
            game.get::<players::Speed>(*p2).map(|speed| speed.value),
            None
        );
        Ok(())
    }

    #[test]
    #[ignore = "needs countering a triggered ability: every counter fixture targets spell() only, so casting Cancel at the speed trigger is rejected NoLegalTargets"]
    fn a_countered_speed_trigger_still_consumes_the_once_each_turn_triggering() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BURNOUT_BASHTRONAUT])
                .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
                .mana_pool(mana![R, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([
            p1.cast(bolt_1).targeting(p2),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.trigger_sources(), [*p1.id]);
        let trigger = game
            .stack()
            .objects
            .iter()
            .find_map(|object| match object {
                ZoneObject::Trigger {
                    ability,
                    source_name: None,
                } => Some(*ability),
                ZoneObject::Trigger { .. } | ZoneObject::Card { .. } => None,
            })
            .expect("the sourceless speed trigger is on the stack");

        game.play([p1.pass_priority(), p2.cast(cancel).targeting(*trigger)])?;
        assert!(game.last_rejection().is_none());
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1),
            "the countered trigger never increased speed"
        );
        assert_eq!(game.stack().count(), 0);

        game.play([p1.cast(bolt_2).targeting(p2)])?;
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(1),
            "the countered trigger consumed this turn's one triggering"
        );
        assert_eq!(game.trigger_sources(), Vec::<bevy::prelude::Entity>::new());
        Ok(())
    }

    #[test]
    fn max_speed_grants_double_strike_at_speed_four() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BURNOUT_BASHTRONAUT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN]).hand([
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
                LIGHTNING_BOLT,
            ]),
            P2,
        ]);
        let [bashtronaut] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BURNOUT_BASHTRONAUT)?;
        let [mountain_1, mountain_2, mountain_3, mountain_4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(MOUNTAIN)?;
        let [bolt_1, bolt_2, bolt_3, bolt_4] =
            game.player(p1).cards_in(HAND).exactly::<4>(LIGHTNING_BOLT)?;

        for (expected_speed, (mountain, bolt)) in [
            (2, (mountain_1, bolt_1)),
            (3, (mountain_2, bolt_2)),
            (4, (mountain_3, bolt_3)),
        ] {
            game.play([
                p1.activate_ability(mountain.ability()),
                p1.cast(bolt).targeting(p2),
            ])?;
            game.pass_priority_all()?;
            game.pass_priority_all()?;
            assert_eq!(
                game.get::<players::Speed>(*p1).map(|speed| speed.value),
                Some(expected_speed),
                "bolted with {mountain:?}"
            );
            game.play([p1.end_turn(), p2.end_turn()])?;
            for _ in 0..3 {
                if game.turn().active == p1.id && game.priority_player() == Some(p1.id) {
                    break;
                }
                game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
                for _ in 0..4 {
                    if game.priority_player() == Some(p1.id) {
                        break;
                    }
                    if game.pending_choice().is_none() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(4)
        );
        game.play([
            p1.activate_ability(mountain_4.ability()),
            p1.cast(bolt_4).targeting(p2),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(4),
            "an opponent losing life at speed 4 queues no trigger"
        );
        assert_eq!(game.trigger_sources(), Vec::<bevy::prelude::Entity>::new());
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bashtronaut, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::double_strike().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn max_speed_grants_its_ability_to_a_noncreature_permanent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                AMONKHET_RACEWAY,
                GRIZZLY_BEARS,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ])
            .hand([LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT]),
            P2,
        ]);
        let [raceway] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AMONKHET_RACEWAY)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [mountain_1, mountain_2, mountain_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        let [bolt_1, bolt_2, bolt_3] =
            game.player(p1).cards_in(HAND).exactly::<3>(LIGHTNING_BOLT)?;

        for (expected_speed, (mountain, bolt)) in [
            (2, (mountain_1, bolt_1)),
            (3, (mountain_2, bolt_2)),
            (4, (mountain_3, bolt_3)),
        ] {
            game.play([
                p1.activate_ability(mountain.ability()),
                p1.cast(bolt).targeting(p2),
            ])?;
            game.pass_priority_all()?;
            game.pass_priority_all()?;
            assert_eq!(
                game.get::<players::Speed>(*p1).map(|speed| speed.value),
                Some(expected_speed)
            );
            game.play([p1.end_turn(), p2.end_turn()])?;
            for _ in 0..3 {
                if game.turn().active == p1.id && game.priority_player() == Some(p1.id) {
                    break;
                }
                game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
                for _ in 0..4 {
                    if game.priority_player() == Some(p1.id) {
                        break;
                    }
                    if game.pending_choice().is_none() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(4)
        );
        game.play([p1
            .activate_ability(raceway.activated_ability_at(vocabulary::terms::AbilityIndex(1)))
            .targeting(bears)])?;
        assert!(
            game.last_rejection().is_none(),
            "702.178a: the land has its max speed ability at speed 4, got {:?}",
            game.last_rejection()
        );
        game.pass_priority_all()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::haste().id),
                    "702.178a: the target creature gains haste until end of turn"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn max_speed_granted_activated_ability_works_from_the_graveyard_at_speed_four() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                BURNOUT_BASHTRONAUT,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ])
            .graveyard([LOXODON_SURVEYOR])
            .hand([LIGHTNING_BOLT, LIGHTNING_BOLT, LIGHTNING_BOLT]),
            P2,
        ]);
        let [
            mountain_1,
            mountain_2,
            mountain_3,
            mountain_4,
            mountain_5,
            mountain_6,
        ] = game.player(p1).cards_in(BATTLEFIELD).exactly::<6>(MOUNTAIN)?;
        let [bolt_1, bolt_2, bolt_3] =
            game.player(p1).cards_in(HAND).exactly::<3>(LIGHTNING_BOLT)?;
        let [loxodon] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LOXODON_SURVEYOR)?;

        for (expected_speed, (mountain, bolt)) in [
            (2, (mountain_1, bolt_1)),
            (3, (mountain_2, bolt_2)),
            (4, (mountain_3, bolt_3)),
        ] {
            game.play([
                p1.activate_ability(mountain.ability()),
                p1.cast(bolt).targeting(p2),
            ])?;
            game.pass_priority_all()?;
            game.pass_priority_all()?;
            assert_eq!(
                game.get::<players::Speed>(*p1).map(|speed| speed.value),
                Some(expected_speed)
            );
            game.play([p1.end_turn(), p2.end_turn()])?;
            for _ in 0..3 {
                if game.turn().active == p1.id && game.priority_player() == Some(p1.id) {
                    break;
                }
                game.play([p1.pass_to(MAIN_1), p2.pass_to(MAIN_1)])?;
                for _ in 0..4 {
                    if game.priority_player() == Some(p1.id) {
                        break;
                    }
                    if game.pending_choice().is_none() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        assert_eq!(
            game.get::<players::Speed>(*p1).map(|speed| speed.value),
            Some(4)
        );
        game.play([
            p1.activate_ability(mountain_4.ability()),
            p1.activate_ability(mountain_5.ability()),
            p1.activate_ability(mountain_6.ability()),
            p1.activate_ability(loxodon.activated_ability_at(vocabulary::terms::AbilityIndex(0))),
        ])?;
        assert!(
            game.last_rejection().is_none(),
            "702.178b: the granted ability works from the graveyard at max speed, got {:?}",
            game.last_rejection()
        );
        game.pass_priority_all()?;
        assert!(
            game.moved(loxodon).to(EXILE).of(p1),
            "702.178b: paying the cost exiles this card from the graveyard"
        );
        let [
            _draw_step_1,
            _draw_step_2,
            _draw_step_3,
            _drawn_by_the_ability,
        ] = game.player(p1).cards_in(HAND).exactly::<4>(GRIZZLY_BEARS)?;
        Ok(())
    }
}

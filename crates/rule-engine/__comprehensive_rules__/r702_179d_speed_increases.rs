use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, Res, ResMut};

use crate::Attempt;
use crate::Did;
use crate::PLAYER;
use crate::Resolve;
use crate::YOU;
use crate::abilities;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use magic_vocabulary::LOSE_LIFE;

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
        keyword: None,
        event: PLAYER.provided(LOSE_LIFE).into(),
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
    use crate::HAND;
    use crate::mana;
    use crate::players;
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
}

use bevy::prelude::{Commands, Entity, MessageReader, Query, Res, ResMut};

use crate::abilities;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use vocabulary::card_text::effects::RESULT_OBJECTS;
use vocabulary::logic;

/// 603.7. An effect may create a delayed triggered ability that can do something at a later time.
/// A delayed triggered ability will contain “when,” “whenever,” or “at,” although that word won’t
/// usually begin the ability.
///
/// # See also
///
/// 603.7b A delayed triggered ability will trigger only once—the next time its trigger event
/// occurs—unless it has a stated duration, such as “this turn.” If its trigger event occurs more
/// than once simultaneously and the ability doesn’t have a stated duration, the controller of the
/// delayed triggered ability chooses which event causes the ability to trigger.
///
/// 603.7c A delayed triggered ability that refers to a particular object still affects it even if
/// the object changes characteristics. However, if that object is no longer in the zone it’s
/// expected to be in at the time the delayed triggered ability resolves, the ability won’t affect
/// it. (Note that if that object left that zone and then returned, it’s a new object and thus won’t
/// be affected. See rule 400.7.)
///
/// 603.7e If an activated or triggered ability creates a delayed triggered ability, the source of
/// that delayed triggered ability is the same as the source of that other ability. The controller
/// of that delayed triggered ability is the player who controlled that other ability as it
/// resolved.
///
/// # Notes
///
/// 508.4. If a creature is put onto the battlefield attacking, its controller chooses which
/// defending player, planeswalker a defending player controls, or battle a defending player
/// protects it’s attacking as it enters the battlefield (unless the effect that put it onto the
/// battlefield specifies what it’s attacking). Similarly, if an effect states that a creature is
/// attacking, its controller chooses which defending player, planeswalker a defending player
/// controls, or battle a defending player protects it’s attacking (unless the effect has already
/// specified). Such creatures are “attacking” but, for the purposes of trigger events and effects,
/// they never “attacked.”
///
/// 802.3. As the attacking player declares each attacking creature, they choose a defending player,
/// a planeswalker controlled by a defending player, or a battle protected by a defending player for
/// it to attack. See rule 508, “Declare Attackers Step.”
///
/// Mobilize's tokens attack the player named by the `Attack` event, which is the defending player
/// (506.2, 508.4). With several defending players (802.2) the controller's choice is not modelled,
/// and neither is attacking a planeswalker or battle.
///
/// A `BeginningOfNext` delayed triggered ability fires at the next beginning of its step for the
/// players it names: `the_next(STEP)` any player's, `the_next(STEP).of(YOU)` the controller's
/// (rebound, 702.88a “your next upkeep”). `beginning_of_next_cleanup` (Waylay's knight tokens)
/// names every player, as its text does.
///
/// A `BeginningOfStep` delayed triggered ability is not consumed when it queues: epic
/// (702.50a, “at the beginning of each of your upkeeps for the rest of the game”) has a
/// stated duration, so it triggers at every matching step beginning (603.7b).
///
/// Known bug: a dashed permanent that left the battlefield and returned is still
/// affected at the next end step, against 603.7c: "if that object left that zone
/// and then returned, it's a new object and thus won't be affected." The move
/// performer follows the `LeftZone` chain to the newest object, so a zone check
/// on the ability's object passes for the returned object; fix: check `from` on
/// the object the ability names before following the zone chain
/// (`mtds/effect_performer/move_to_zone.rs`).
///
/// A reflexive delayed triggered ability (`TriggerEvent::Immediately`, built by
/// `when_you_do`) is checked immediately after being created (603.12): this system
/// queues it on the stack the next time it runs, whatever step is current, and the
/// objects it was created with (the acting effect’s `created`, 702.154a’s tapped
/// creature) travel with it as its `RESULT_OBJECTS`.
pub fn r603_7_delayed_triggered_abilities(
    mut steps: MessageReader<turns::StepStarted>,
    mut commands: Commands,
    mut queue: ResMut<stack::TriggerQueue>,
    delayed: Query<(Entity, &stack::DelayedTrigger)>,
    state: Res<turns::TurnState>,
    players: players::Players,
    answers: rules::Rules,
) {
    let state = state.into_inner();
    let started: Vec<turns::Step> = steps.read().map(|step| **step).collect();
    if !started.is_empty() || !delayed.is_empty() {
        bevy::log::trace!(target: "verdigris::603.7", started = ?started, delayed_count = delayed.iter().count(), current_step = ?state.turn.step, active = ?state.turn.active, "delayed trigger system run");
    }
    let immediate: Vec<(Entity, stack::DelayedTrigger)> = delayed
        .iter()
        .filter_map(|(entity, trigger)| match trigger.ability.event {
            abilities::TriggerEvent::Immediately => Some((entity, trigger.clone())),
            abilities::TriggerEvent::BeginningOfStep(_, _)
            | abilities::TriggerEvent::BeginningOfNext(_, _)
            | abilities::TriggerEvent::Provided { .. } => None,
        })
        .collect();
    for (entity, trigger) in immediate {
        bevy::log::trace!(target: "verdigris::603.12", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, effect = ?trigger.ability.effect.kind, "reflexive delayed trigger checked immediately after creation, queueing on stack");
        commands.entity(entity).despawn();
        let event_args = stack::TriggerEventArgs {
            args: vec![(
                RESULT_OBJECTS,
                logic::ArgValue::Entities(trigger.objects.clone()),
            )],
            ..stack::TriggerEventArgs::EMPTY
        };
        queue.push_checked_with_controller(
            trigger.source,
            Some(trigger.controller),
            trigger.ability,
            &answers,
            event_args,
        );
    }
    for step in &started {
        for (entity, trigger) in delayed.iter() {
            bevy::log::trace!(target: "verdigris::603.7", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, step = ?*step, active = ?state.turn.active, event = ?trigger.ability.event, effect = ?trigger.ability.effect.kind, "delayed trigger considered at step");
        }
        let ready: Vec<(Entity, stack::DelayedTrigger, bool)> = delayed
            .iter()
            .filter_map(|(entity, trigger)| {
                let consumed = match &trigger.ability.event {
                    abilities::TriggerEvent::BeginningOfNext(expected, who) => (*step == *expected
                        && {
                            let in_turn_order = players.in_turn_order();
                            who.resolve(Some(trigger.controller), &in_turn_order)
                                .contains(&state.turn.active)
                        })
                    .then_some(true),
                    abilities::TriggerEvent::BeginningOfStep(expected, _) => (*step == *expected
                        && state.turn.active == trigger.controller)
                        .then_some(false),
                    abilities::TriggerEvent::Provided { .. }
                    | abilities::TriggerEvent::Immediately => None,
                }?;
                Some((entity, trigger.clone(), consumed))
            })
            .collect();
        for (entity, trigger, consumed) in ready {
            bevy::log::trace!(target: "verdigris::603.7", entity = ?entity, source = ?trigger.source, controller = ?trigger.controller, objects = ?trigger.objects, consumed, "delayed trigger ready, queueing on stack");
            if consumed {
                commands.entity(entity).despawn();
            }
            let event_args = stack::TriggerEventArgs {
                args: vec![(
                    RESULT_OBJECTS,
                    logic::ArgValue::Entities(trigger.objects.clone()),
                )],
                ..stack::TriggerEventArgs::EMPTY
            };
            queue.push_checked_with_controller(
                trigger.source,
                Some(trigger.controller),
                trigger.ability,
                &answers,
                event_args,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn waylay_on_the_opponents_turn_is_gone_after_that_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([WAYLAY]).mana_pool(mana![2, W]), P2.active()]);
        let [waylay] = game.player(p1).cards_in(HAND).exactly::<1>(WAYLAY)?;
        game.play([
            p2.pass_priority(),
            p1.cast(waylay).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 3);
        for _ in 0..60 {
            if game.turn().active == p1.id {
                break;
            }
            if let Some(actions::Choice::Pick(pick)) = game.pending_choice() {
                let all: Vec<_> = pick.fixed().unwrap().iter().copied().collect();
                game.play([p1.order_triggers([all[0], all[1], all[2]])])?;
            }
            game.pass_priority_all()?;
        }
        assert_eq!(game.turn().active, p1.id);
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            0,
            "603.7b: the next cleanup step was the opponent's"
        );
        Ok(())
    }
}

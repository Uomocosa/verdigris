use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::{Entity, With, World};

use crate::Game;
use crate::ORDER_TRIGGERS;
use crate::actions;
use crate::cards;
use crate::players;
use crate::stack;
use crate::zones;

/// 603.3. Once an ability has triggered, its controller puts it on the stack as an object that’s
/// not a card the next time a player would receive priority. See rule 117, “Timing and Priority.”
/// The ability becomes the topmost object on the stack. It has the text of the ability that
/// created it, and no other characteristics. It remains on the stack until it’s countered, it
/// resolves, a rule causes it to be removed from the stack, or an effect moves it elsewhere.
///
/// # See also
///
/// 603.3a A triggered ability is controlled by the player who controlled its source at the time it
/// triggered, unless it’s a delayed triggered ability. To determine the controller of a delayed
/// triggered ability, see rules 603.7d–f.
///
/// 108.4a If anything asks for the controller of a card that doesn’t have one (because it’s not a
/// permanent or spell), use its owner instead.
///
/// 603.3b If multiple abilities have triggered since the last time a player received priority, the
/// abilities are placed on the stack in a two-part process. First, each player, in APNAP order,
/// puts each triggered ability they control with a trigger condition that isn’t another ability
/// triggering on the stack in any order they choose. (See rule 101.4.) Second, each player, in
/// APNAP order, puts all remaining triggered abilities they control on the stack in any order
/// they choose. Then the game once again checks for and performs state-based actions until none
/// are performed, then abilities that triggered during this process go on the stack. This process
/// repeats until no new state-based actions are performed and no abilities trigger. Then the
/// appropriate player gets priority.
///
/// 113.3b Activated abilities have a cost and an effect. They are written as “[Cost]: [Effect.]
/// [Activation instructions (if any).]” A player may activate such an ability whenever they have
/// priority. Doing so puts it on the stack, where it remains until it’s countered, it resolves, or
/// it otherwise leaves the stack. See rule 602, “Activating Activated Abilities.”
///
/// 113.3c Triggered abilities have a trigger condition and an effect. They are written as
/// “[Trigger condition], [effect],” and include (and usually begin with) the word “when,”
/// “whenever,” or “at.” Whenever the trigger event occurs, the ability is put on the stack the
/// next time a player would receive priority and stays there until it’s countered, it resolves,
/// or it otherwise leaves the stack. See rule 603, “Handling Triggered Abilities.”
///
/// 602.2a The player announces that they are activating the ability. If an activated ability is
/// being activated from a hidden zone, the card that has that ability is revealed (see rule
/// 701.20a). That ability is created on the stack as an object that’s not a card. It becomes the
/// topmost object on the stack. It has the text of the ability that created it, and no other
/// characteristics. Its controller is the player who activated the ability. The ability remains
/// on the stack until it’s countered, it resolves, or an effect moves it elsewhere.
pub fn r603_3_triggers_on_stack(world: &mut World) {
    let sequence_pending = world.resource::<stack::ResolutionMayState>().sequence_pending;
    let pending_choice = world.resource::<actions::PendingChoice>();
    if pending_choice.is_some() || pending_choice.blocks_priority_or_held_sequence(sequence_pending)
    {
        return;
    }
    let pending = world.resource_mut::<stack::TriggerQueue>().take_pending();
    if !pending.is_empty() {
        let mut controllers = world.query::<&cards::Controller>();
        let mut owners = world.query::<&cards::Owner>();
        for trigger in pending {
            bevy::log::trace!(target: "verdigris::603.3", source = ?trigger.source, controller = ?trigger.controller, event_args = ?trigger.event_args, effect = ?trigger.ability.effect.kind, "pending trigger taken from queue");
            let Some(controller) = trigger
                .controller
                .or_else(|| {
                    controllers.get(world, trigger.source).ok().map(|controller| **controller)
                })
                .or_else(|| owners.get(world, trigger.source).ok().map(|owner| **owner))
            else {
                continue;
            };
            world.spawn((cards::Controller(controller), trigger));
        }
    }
    let Ok(apnap) = world.run_system_once(|game: Game| game.players_in_apnap_order()) else {
        return;
    };
    let mut held: Vec<(players::PlayerId, Entity)> = world
        .query_filtered::<(Entity, &cards::Controller), With<stack::PendingTrigger>>()
        .iter(world)
        .map(|(instance, controller)| (**controller, instance))
        .collect();
    held.sort_by_key(|(controller, _)| apnap_position(&apnap, *controller));
    let mut groups: Vec<Vec<(players::PlayerId, Entity)>> = Vec::new();
    for (controller, instance) in held {
        let continues_run = groups.last().is_some_and(|group| {
            group.first().is_some_and(|first| {
                let (first_controller, _) = first;
                first_controller == &controller
            })
        });
        if continues_run {
            if let Some(group) = groups.last_mut() {
                group.push((controller, instance));
            }
        } else {
            groups.push(vec![(controller, instance)]);
        }
    }
    for group in groups {
        if group.len() == 1 {
            let mut single = group;
            if let Some((_, instance)) = single.pop() {
                put_on_stack(world, instance);
            }
            continue;
        }
        let Some((controller, _)) = group.first() else {
            continue;
        };
        let controller = *controller;
        let among: Vec<Entity> = group.iter().map(|(_, instance)| *instance).collect();
        world.write_message(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: ORDER_TRIGGERS,
            player: controller,
            source: None,
            among: actions::Candidates::Fixed(among.iter().copied().collect()),
            count: actions::Count::exactly(u32::try_from(among.len()).unwrap_or(u32::MAX)),
            ordered: true,
        })));
        let _ = world.run_system_once(actions::bevy_systems::show_asks::show_asks);
        return;
    }
}

fn apnap_position(order: &[players::PlayerId], player: players::PlayerId) -> usize {
    order.iter().position(|candidate| *candidate == player).unwrap_or(usize::MAX)
}

fn put_on_stack(world: &mut World, instance: Entity) {
    let mut zones = world.query::<(Entity, &zones::ZoneName)>();
    let Some(stack) = zones
        .iter(world)
        .find(|(_, zone)| **zone == zones::ZoneName::Stack)
        .map(|(entity, _)| entity)
    else {
        return;
    };
    let Ok(mut held) = world.get_entity_mut(instance) else {
        return;
    };
    let Some(trigger) = held.get::<stack::PendingTrigger>().cloned() else {
        return;
    };
    bevy::log::trace!(target: "verdigris::603.3", instance = ?instance, source = ?trigger.source, pair = ?trigger.ability.pair, event_args = ?trigger.event_args, "putting trigger on stack");
    held.remove::<stack::PendingTrigger>();
    held.insert((
        zones::InZone(stack),
        stack::AbilityOnStack {
            pair: trigger.ability.pair,
            source: trigger.source,
            intervening_if: trigger.ability.intervening_if,
            effect: trigger.ability.effect,
            event_args: trigger.event_args,
            looks_back: trigger.looks_back,
            activation: None,
        },
    ));
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;

    #[test]
    fn soul_warden_trigger_goes_on_the_stack_before_priority() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 1);
        assert!(game.stack().has_trigger(SOUL_WARDEN.trigger()));
        assert!(game.stack().has_no(SOUL_WARDEN));
        let [trigger] = game.stack().exactly_trigger::<1>(SOUL_WARDEN.trigger())?;
        let controller = game.get::<cards::Controller>(trigger).unwrap();
        assert_eq!(*controller, p1.id);
        assert!(!game.has::<crate::cards::CardDefinition>(trigger));
        Ok(())
    }
}

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Added, Commands, Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::CHOOSE_TARGETS;
use crate::Did;
use crate::THIS;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use magic_vocabulary::terms;

type NewTrigger<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::Controller,
        &'static stack::AbilityOnStack,
    ),
    Added<stack::AbilityOnStack>,
>;

/// 603.3d The remainder of the process for putting a triggered ability on the stack is identical to
/// the process for casting a spell listed in rules 601.2c–d. If a choice is required when the
/// triggered ability goes on the stack but no legal choices can be made for it, or if a rule or a
/// continuous effect otherwise makes the ability illegal, the ability is simply removed from the
/// stack.
///
/// # See also
///
/// 115.1d A triggered ability is targeted if it identifies something it will affect by using the
/// phrase “target [something],” where the “something” is a phrase that describes an object and/or
/// player. The target(s) are chosen as the ability is put on the stack; see rule 603.3d.
pub fn r603_3d_trigger_targets() -> ScheduleConfigs<ScheduleSystem> {
    (ask_for_trigger_targets, take_the_chosen_trigger_target).chain()
}

fn ask_for_trigger_targets(
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    instances: NewTrigger<'_, '_>,
    answers: datalog::Answers,
) {
    for (instance, controller, ability) in &instances {
        let Some(target) = ability.effect.target.clone() else {
            continue;
        };
        if target == effects::Target::from(THIS) {
            continue;
        }
        let choice = actions::PickChoice {
            id: CHOOSE_TARGETS,
            player: **controller,
            source: Some(instance),
            among: actions::Candidates::Matching {
                filter: target.filter.clone(),
                context: events::AbilityContext {
                    spell_or_ability: instance,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::from_range(target.min, target.count),
            ordered: false,
        };
        let has_legal = match datalog::Solver::pick_candidates(&answers, &choice, choice.player) {
            Ok(listed) => listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal),
            Err(error) => {
                failures.push(error);
                false
            }
        };
        if !has_legal && target.min > 0 {
            commands.entity(instance).despawn();
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(choice)));
    }
}

fn take_the_chosen_trigger_target(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut became_target: MessageWriter<Did<events::BecomeTarget>>,
    instances: Query<&stack::AbilityOnStack>,
    players: Query<(), With<players::Player>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != CHOOSE_TARGETS {
            continue;
        }
        let actions::Action::Choose(targets) = &answered.answer else {
            continue;
        };
        let Some(instance) = choice.source else {
            continue;
        };
        if instances.get(instance).is_err() {
            continue;
        }
        for chosen in targets {
            let target = if players.get(*chosen).is_ok() {
                terms::ObjectOrPlayer::Player(terms::PlayerId(*chosen))
            } else {
                terms::ObjectOrPlayer::Object(*chosen)
            };
            became_target.write(Did(events::BecomeTarget {
                target,
                targeted_by: instance,
            }));
        }
        let mut entity = commands.entity(instance);
        entity.insert(stack::ChosenTargets {
            targets: targets.clone(),
            answered: 0,
        });
        if let Some(first) = targets.first() {
            entity.insert(stack::ChosenTarget(*first));
        }
        entity.remove::<stack::CastingStage>();
    }
}

#[cfg(test)]
mod tests {

    use crate::mana;
    use crate::testing::*;

    use crate::HAND;

    #[test]
    fn untargeted_trigger_does_not_ask_for_a_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SOUL_WARDEN]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert!(game.stack().has_trigger(SOUL_WARDEN.trigger()));
        assert!(game.target_choice().is_none());
        Ok(())
    }

    #[test]
    #[ignore = "needs a targeted trigger whose filter can have no legal choices: 603.3d"]
    fn trigger_with_no_legal_target_is_removed_from_the_stack() {}
}

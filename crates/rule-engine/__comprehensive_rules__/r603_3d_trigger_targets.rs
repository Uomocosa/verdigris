use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Added, Commands, Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Did;
use crate::TARGET;
use crate::THIS;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use vocabulary::terms;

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
            id: TARGET,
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
        if choice.id != TARGET {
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
        });
        if let Some(first) = targets.first() {
            entity.insert(stack::ChosenTarget(*first));
        }
        entity.remove::<stack::CastingStage>();
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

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

    #[test]
    fn forked_branch_garami_returns_a_spirit_card_twice() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([FORKED_BRANCH_GARAMI])
                    .graveyard([SPIRIT_OF_THE_LABYRINTH, DISOWNED_ANCESTOR]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [garami] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FORKED_BRANCH_GARAMI)?;
        let [labyrinth] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SPIRIT_OF_THE_LABYRINTH)?;
        let [ancestor] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.tick();
        game.play([
            p1.arrange_graveyard([labyrinth, ancestor]),
            p2.cast(murder).targeting(garami).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(garami).to(GRAVEYARD).of(p1));
        let instances: Vec<Entity> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            2,
            "603.3b: two soulshift triggers to order"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        let expected = pick(1).from([*labyrinth, *ancestor]);
        assert_eq!(
            game.target_choice(),
            Some(expected.clone()),
            "702.46a: only a Spirit card with mana value 4 or less is a legal target; Garami itself has mana value 5"
        );
        game.play([TestPlayerActions::of(p1).targeting(labyrinth)])?;
        assert_eq!(game.target_choice(), Some(expected));
        game.play([TestPlayerActions::of(p1).targeting(ancestor)])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.accept()])?;
        assert!(game.player(p1).cards_in(HAND).has(SPIRIT_OF_THE_LABYRINTH));
        assert!(game.player(p1).cards_in(HAND).has(DISOWNED_ANCESTOR));
        Ok(())
    }

    #[test]
    fn both_soulshifts_targeting_one_spirit_return_it_only_once() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([FORKED_BRANCH_GARAMI]).graveyard([SPIRIT_OF_THE_LABYRINTH]),
                P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
            ]);
        let [garami] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FORKED_BRANCH_GARAMI)?;
        let [spirit] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SPIRIT_OF_THE_LABYRINTH)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p2.cast(murder).targeting(garami).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(garami).to(GRAVEYARD).of(p1));
        let instances: Vec<Entity> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            2,
            "702.46b: two soulshift triggers to order"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        let expected = pick(1).from([*spirit]);
        assert_eq!(game.target_choice(), Some(expected.clone()));
        game.play([TestPlayerActions::of(p1).targeting(spirit)])?;
        assert_eq!(game.target_choice(), Some(expected));
        game.play([TestPlayerActions::of(p1).targeting(spirit)])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.player(p1).cards_in(HAND).has(SPIRIT_OF_THE_LABYRINTH));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SPIRIT_OF_THE_LABYRINTH));
        Ok(())
    }
}

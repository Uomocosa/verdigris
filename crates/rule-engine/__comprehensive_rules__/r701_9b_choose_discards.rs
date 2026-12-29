use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, Res, ResMut};

use crate::Attempt;
use crate::HAND;
use crate::STACK;
use crate::actions;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::rust;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.9b By default, effects that cause a player to discard a card allow the affected player to
/// choose which card to discard. Some effects, however, require a random discard or allow another
/// player to choose which card is discarded.
///
/// # Notes
///
/// The instructions after a discard in the same effect wait for the discard, as the
/// untargeted `Choose` waits for its answer (608.2d, `r608_2d_choose_on_resolution`):
/// `split_at_choose` holds them and `r608_2_r608_2c_resolve` keeps them in the same hold
/// (`ResolutionMayState::answer_choose`), released here once the discard is written (or
/// no discard can happen), so a following instruction runs only after the chosen card
/// is discarded (608.2c, "follows its instructions in the order written"). A discard
/// nested inside another kind (a conditional branch, `Each`) is not split that way, so
/// instructions after it can still settle first. If the discarding player leaves the
/// game while the choice is pending (800.4a), they have no hand to choose from, so the
/// request counts as answered and the rest runs; if the spell itself left the stack
/// with its caster, the whole hold is dropped instead.
pub fn r701_9b_choose_discards() -> ScheduleConfigs<ScheduleSystem> {
    (ask_which_cards, discard_chosen_cards).chain()
}

fn release(
    may: &mut stack::ResolutionMayState,
    resolutions: &mut MessageWriter<stack::Resolution>,
    spell: Entity,
) {
    if may.answer_choose(spell) {
        resolutions.write(stack::Resolution(spell));
    }
}

fn ask_which_cards(
    mut requests: MessageReader<actions::DiscardRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut discards: MessageWriter<Attempt<events::Discard>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    players: players::Players,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for request in requests.read() {
        let Some(affected) =
            players.still_in_the_game().into_iter().find(|player| player.id == request.player)
        else {
            release(may, &mut resolutions, request.spell);
            continue;
        };
        let hand: Vec<Entity> = affected.hand().into_iter().map(|card| *card).collect();
        if !rust::Evaluator::legal(
            &answers,
            &events::Discard {
                cards: hand.clone(),
                cause: request.cause,
            },
        ) {
            release(may, &mut resolutions, request.spell);
            continue;
        }
        if hand.len() <= usize::try_from(request.count).unwrap_or(usize::MAX) {
            discards.write(Attempt(events::Discard {
                cards: hand,
                cause: request.cause,
            }));
            release(may, &mut resolutions, request.spell);
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::discard::DISCARD,
            player: request.player,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::Filter::from_in_zone(HAND.of(rules::YOU)),
                context: events::AbilityContext {
                    spell_or_ability: *request.player,
                },
                check: actions::CandidateCheck::Discard {
                    cause: request.cause,
                    spell: request.spell,
                },
            },
            count: actions::Count::exactly(request.count),
            ordered: false,
        })));
    }
}

fn discard_chosen_cards(
    mut answers: MessageReader<actions::Answered>,
    mut discards: MessageWriter<Attempt<events::Discard>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    queue: Res<actions::AskQueue>,
    players: players::Players,
    stacks: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
) {
    let may = may.as_mut();
    let queue = queue.into_inner();
    let players_who_left = players.players_who_left();
    let requested: Vec<Entity> = queue
        .iter()
        .filter_map(|ask| {
            let actions::Choice::Pick(pick) = &**ask else {
                return None;
            };
            if !players_who_left.contains(&pick.player) {
                return None;
            }
            match &pick.among {
                actions::Candidates::Matching {
                    check: actions::CandidateCheck::Discard { spell, .. },
                    ..
                } => Some(*spell),
                _ => None,
            }
        })
        .collect();
    for spell in requested {
        if may.choose_pending != Some(spell) || may.choose_outstanding == 0 {
            continue;
        }
        let on_stack = stacks.get(spell).is_ok_and(|zone| zones.contains(STACK, **zone));
        if on_stack {
            bevy::log::trace!(
                target: "verdigris::800.4a",
                ?spell,
                "the discarding player left the game, so the discard counts as answered and the rest runs"
            );
            release(may, &mut resolutions, spell);
        } else {
            bevy::log::trace!(
                target: "verdigris::800.4a",
                ?spell,
                "the held spell is no longer on the stack, so the held discard choice is dropped whole"
            );
            if may.pending == Some(spell) {
                may.pending = None;
            }
            may.choose_pending = None;
            may.choose_rest = None;
            may.choose_outstanding = 0;
        }
    }
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::discard::DISCARD {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        discards.write(Attempt(events::Discard {
            cards: chosen.clone(),
            cause: events::Discard::ID,
        }));
        let actions::Candidates::Matching {
            check: actions::CandidateCheck::Discard { spell, .. },
            ..
        } = &choice.among
        else {
            continue;
        };
        release(may, &mut resolutions, *spell);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;
    use vocabulary::logic::event::Event;

    use crate::actions;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn mind_rot_makes_the_target_choose_two_cards_to_discard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.battlefield([FOREST]).hand([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(mind_rot).targeting(p2).end_turn(), p2.end_turn()])?;
        assert_eq!(game.priority().holder, None);
        assert_eq!(game.turn().step, turns::Step::PrecombatMain);
        assert_eq!(game.turn().number, 1);

        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending discard choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                let legal: BTreeSet<Entity> = listed
                    .iter()
                    .filter(|(_, legality)| *legality == rules::Legality::Legal)
                    .map(|(entity, _)| *entity)
                    .collect();
                assert_eq!(legal, BTreeSet::from([*bears, *bolt, *murder]));
                assert!(listed.iter().any(|(entity, legality)| *entity == *forest
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::NotMatching)
                    )));
            })
            .unwrap();

        game.play([p2.discard([bears, bolt])])?;
        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bolt_buried, bears_buried])])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
        assert!(game.player(p2).cards_in(HAND).has(MURDER));
        Ok(())
    }

    #[test]
    fn mind_rot_discards_nothing_when_the_target_cant_discard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.battlefield([TEST_CANT_DISCARD]).hand([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(mind_rot).targeting(p2).end_turn(), p2.end_turn()])?;

        let choice = actions::PickChoice {
            id: events::discard::DISCARD,
            player: p2.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::Filter::from_in_zone(HAND.of(rules::YOU)),
                context: events::AbilityContext {
                    spell_or_ability: *p2,
                },
                check: actions::CandidateCheck::Discard {
                    cause: events::Discard::ID,
                    spell: *p2,
                },
            },
            count: actions::Count::exactly(2),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                for card in [*bears, *bolt, *murder] {
                    assert!(
                        listed.iter().any(|(entity, legality)| *entity == card
                            && matches!(legality, rules::Legality::Illegal(_))),
                        "the cant-discard veto makes every card illegal"
                    );
                }
            })
            .unwrap();

        let chooser_pick = actions::PickChoice {
            id: events::discard::DISCARD,
            player: p2.id,
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::Filter::from_in_zone(HAND.of(rules::YOU)),
                context: events::AbilityContext {
                    spell_or_ability: *p1,
                },
                check: actions::CandidateCheck::Discard {
                    cause: events::Discard::ID,
                    spell: *p1,
                },
            },
            count: actions::Count::exactly(2),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed = datalog::Solver::pick_candidates(
                    &answers,
                    &chooser_pick,
                    chooser_pick.player,
                )
                .unwrap();
                for card in [*bears, *bolt, *murder] {
                    assert!(
                        listed.iter().any(|(entity, legality)| *entity == card
                            && matches!(legality, rules::Legality::Illegal(reasons)
                                if reasons.contains(&rules::Why::Restriction(
                                    TEST_CANT_DISCARD
                                        .restriction::<events::Discard>()
                                        .expect("the cant-discard restriction")
                                )))),
                        "701.9b another player may choose, but 701.9a the discard's player is the cards' owner: the cant-discard veto still makes every hand card illegal"
                    );
                }
            })
            .unwrap();

        assert_eq!(game.player(p2).cards_in(HAND).count(), 3);
        assert!(game.player(p2).cards_in(HAND).has(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(HAND).has(LIGHTNING_BOLT));
        assert!(game.player(p2).cards_in(HAND).has(MURDER));
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        Ok(())
    }

    #[test]
    fn faithless_salvagings_draw_waits_for_the_discard_choice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS, WATCHWOLF, FOREST]).mana_pool(mana![1, R]),
            P2,
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }

        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            3,
            "608.2c: the draw instruction follows the discard in the text, so nothing is drawn before the discard is chosen"
        );
        game.play([p1.discard([bears])])?;
        game.tick();
        game.tick();
        assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
        Ok(())
    }

    #[test]
    fn a_player_who_leaves_during_the_discard_choice_does_not_stop_the_game() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.hand([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER]),
            P3,
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        game.play([
            p1.cast(mind_rot).targeting(p2).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "the discard choice is pending"
        );

        game.play([p2.concede()])?;
        for _ in 0..300 {
            if game.turn().number > 1 {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }

        assert_eq!(
            game.turn().number,
            2,
            "800.4a: the game goes on after the discarding player leaves"
        );
        assert!(
            game.moved(mind_rot).to(GRAVEYARD).of(p1),
            "608.2n: Mind Rot finishes resolving"
        );
        Ok(())
    }

    #[test]
    fn a_player_who_leaves_during_the_discard_choice_does_not_stop_the_game_when_the_caster_leaves()
    -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS, WATCHWOLF, FOREST]).mana_pool(mana![1, R]),
            P2,
            P3,
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        game.play([
            p1.cast(salvaging).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "the discard choice is pending"
        );

        game.play([p1.concede()])?;
        for _ in 0..300 {
            if game.turn().number > 1 {
                break;
            }
            if game.priority().holder.is_some() {
                game.pass_priority_all()?;
            } else {
                game.tick();
            }
        }

        assert_eq!(
            game.turn().number,
            2,
            "800.4a: the game goes on after the caster leaves"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "800.4a: the caster's spell left the game with them"
        );
        Ok(())
    }
}

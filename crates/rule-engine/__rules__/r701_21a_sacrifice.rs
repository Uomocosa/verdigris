use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.21a To sacrifice a permanent, its controller moves it from the battlefield directly to its
/// owner’s graveyard. A player can’t sacrifice something that isn’t a permanent, or something
/// that’s a permanent they don’t control. Sacrificing a permanent doesn’t destroy it, so
/// regeneration or other effects that replace destruction can’t affect this action.
///
/// # Notes
///
/// `Did<Sacrifice>` is written here, at the burial announcement: 701.21a's action is the move from
/// the battlefield, and 701.8b makes the destroy/sacrifice distinction one of cause, not
/// destination. Leyline of the Void replaces the burial only: 614.6 “If an event is replaced, it
/// never happens. A modified event occurs instead” — the modified event is the same sacrifice,
/// with exile as its destination. 700.4 “dies” means “is put into a graveyard from the
/// battlefield”, so an exiled permanent does not die.
///
/// The instructions after a sacrifice choice in the same effect settle before the answer:
/// the performer writes the `SacrificeRequest` and the following kinds in one pass, so a
/// following instruction runs before the chosen permanent is sacrificed. That differs from
/// 608.2c, "follows its instructions in the order written": Thalia and The Gitrog Monster
/// (when it attacks, sacrifice a creature or land, then draw a card) is not in the pool yet.
/// The untargeted `Choose` waits for its answer (608.2d); this kind does not yet.
/// No ignored test stands for it yet: the shape named here needs that card fixtured first, so no
/// `MockGame` scenario reaches a sacrifice choice with a following instruction.
///
/// # See also
///
/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger event, that
/// ability automatically triggers. The ability doesn’t do anything at this point.
///
/// 702.110b A creature with exploit “exploits a creature” when the controller of the exploit
/// ability sacrifices a creature as that ability resolves.
pub fn r701_21a_sacrifice() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_which_permanent,
        sacrifice_chosen_permanent,
        Attempt::<events::Sacrifice>::resolved_by(sacrifice_permanent),
        push_sacrifice_triggers,
    )
        .chain()
}

fn ask_which_permanent(
    mut requests: MessageReader<events::sacrifice::SacrificeRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut sacrifices: MessageWriter<Attempt<events::Sacrifice>>,
    players: players::Players,
    answers: datalog::Answers,
) {
    for request in requests.read() {
        let Some(affected) =
            players.still_in_the_game().into_iter().find(|player| player.id == request.player)
        else {
            continue;
        };
        let choice = actions::PickChoice {
            id: events::sacrifice::SACRIFICE,
            player: affected.id,
            source: Some(request.source),
            among: actions::Candidates::Matching {
                filter: request.filter.clone() & effects::controlled_by(rules::You),
                context: events::AbilityContext {
                    spell_or_ability: *affected.id,
                },
                check: actions::CandidateCheck::Sacrifice {
                    cause: request.cause,
                },
            },
            count: actions::Count::exactly(request.count),
            ordered: false,
        };
        let legal: Vec<Entity> = datalog::Solver::pick_candidates(&answers, &choice, choice.player)
            .unwrap_or_default()
            .into_iter()
            .filter(|(_, legality)| *legality == rules::Legality::Legal)
            .map(|(entity, _)| entity)
            .collect();
        if legal.len() <= usize::try_from(request.count).unwrap_or(usize::MAX) {
            for permanent in legal {
                sacrifices.write(Attempt(events::Sacrifice {
                    permanent,
                    cause: request.cause,
                    player: request.player,
                    source: request.source,
                }));
            }
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(choice)));
    }
}

fn sacrifice_chosen_permanent(
    mut answers: MessageReader<actions::Answered>,
    mut sacrifices: MessageWriter<Attempt<events::Sacrifice>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::sacrifice::SACRIFICE {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let actions::Candidates::Matching {
            check: actions::CandidateCheck::Sacrifice { cause },
            ..
        } = &choice.among
        else {
            continue;
        };
        for &permanent in chosen {
            sacrifices.write(Attempt(events::Sacrifice {
                permanent,
                cause: *cause,
                player: choice.player,
                source: choice.source.unwrap_or(Entity::PLACEHOLDER),
            }));
        }
    }
}

fn sacrifice_permanent(
    mut sacrifices: MessageReader<Resolve<events::Sacrifice>>,
    mut burials: zones::MoveAnnouncer,
    mut did_sacrifices: MessageWriter<Did<events::Sacrifice>>,
    permanents: Query<(), With<cards::OnBattlefield>>,
) {
    for sacrifice in sacrifices.read() {
        if permanents.get(sacrifice.permanent).is_err() {
            continue;
        }
        burials.to_graveyard(sacrifice.permanent, events::Sacrifice::ID);
        did_sacrifices.write(Did(**sacrifice));
    }
}

fn push_sacrifice_triggers(
    mut sacrifices: MessageReader<Did<events::Sacrifice>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for sacrifice in sacrifices.read() {
        count = count.saturating_add(1);
        let battlefield_sources: Vec<Entity> = sources.iter().collect();
        let mut sources_for_trigger = battlefield_sources.clone();
        if !battlefield_sources.contains(&sacrifice.source) {
            sources_for_trigger.push(sacrifice.source);
        }
        queue.push_provided(&**sacrifice, sources_for_trigger, &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "Sacrifice",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, Query};

    use crate::actions;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, TARGET};
    use vocabulary::keywords::protection;

    #[test]
    fn sacrifice_bypasses_a_cant_destroy_effect() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]),
            P2.battlefield([TEST_SAFE_HAVEN, GRIZZLY_BEARS]),
        ]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Sacrifice>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*bears).to_bits()))
        );
        Ok(())
    }

    #[test]
    fn the_targeted_player_chooses_which_creature_to_sacrifice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]).battlefield([WATCHWOLF]),
            P2.battlefield([GRIZZLY_BEARS, GLADECOVER_SCOUT]),
        ]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [scout] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending sacrifice choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let legal: BTreeSet<Entity> =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player)
                        .unwrap_or_default()
                        .into_iter()
                        .filter(|(_, legality)| *legality == rules::Legality::Legal)
                        .map(|(entity, _)| entity)
                        .collect();
                assert_eq!(legal, BTreeSet::from([*bears, *scout]));
            })
            .unwrap();
        game.play([p2.sacrifice([bears])])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.card(scout).is_in(BATTLEFIELD).of(p2));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        assert!(game.did_rows::<events::Sacrifice>().iter().any(|row| {
            row.arg == *events::Sacrifice::CAUSE
                && row.value == frogmyr::Value::from(crate::RESOLUTION_CAUSE)
        }));
        Ok(())
    }

    #[test]
    fn silumgar_butcher_exploits_a_creature_and_shrinks_a_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SILUMGAR_BUTCHER]).mana_pool(mana![4, B]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([WATCHWOLF]),
        ]);
        let [butcher] = game.player(p1).cards_in(HAND).exactly::<1>(SILUMGAR_BUTCHER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(butcher).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.sacrifice([bears])])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.target_choice().is_some());
        game.play([TestPlayerActions::of(p1).targeting(wolf)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(game.moved(wolf).to(GRAVEYARD).of(p2));
        let [entered_butcher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SILUMGAR_BUTCHER)?;
        assert!(game.card(entered_butcher).is_in(BATTLEFIELD).of(p1));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SILUMGAR_BUTCHER]).mana_pool(mana![4, B]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([WATCHWOLF]),
        ]);
        let [butcher] = game.player(p1).cards_in(HAND).exactly::<1>(SILUMGAR_BUTCHER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(butcher).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }

    #[test]
    fn rot_tide_gargantua_exploits_a_token_but_its_forced_sacrifices_do_not_exploit() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ROT_TIDE_GARGANTUA, RAISE_THE_ALARM]).mana_pool(mana![3, B, B, 1, W]),
            P2.battlefield([GRIZZLY_BEARS, WATCHWOLF]),
        ]);
        let [alarm] = game.player(p1).cards_in(HAND).exactly::<1>(RAISE_THE_ALARM)?;
        let [gargantua_card] = game.player(p1).cards_in(HAND).exactly::<1>(ROT_TIDE_GARGANTUA)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(alarm).pass_priority(), p2.pass_priority()])?;
        let [soldier_exploited, _soldier_kept] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SOLDIER_TOKEN)?;
        game.play([p1.cast(gargantua_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.sacrifice([soldier_exploited])])?;
        assert!(!game.card(soldier_exploited).is_in(BATTLEFIELD).of(p1));
        for _ in 0..30 {
            if matches!(game.pending_choice(), Some(actions::Choice::Pick(_))) {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        game.play([p2.sacrifice([wolf])])?;
        for _ in 0..30 {
            if game.stack().count() == 0 && game.pending_choice().is_none() {
                break;
            }
            if matches!(game.pending_choice(), Some(actions::Choice::Pick(_))) {
                game.play([p2.sacrifice([p2_bears])])?;
            } else {
                game.pass_priority_all()?;
                game.tick();
            }
        }
        assert!(game.moved(wolf).to(GRAVEYARD).of(p2));
        assert!(
            game.card(p2_bears).is_in(BATTLEFIELD).of(p2),
            "702.110b: the sacrifice the Gargantua forced is not an exploit"
        );
        let [gargantua] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROT_TIDE_GARGANTUA)?;
        assert!(game.card(gargantua).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn a_black_sources_ability_cannot_target_a_creature_with_protection_from_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SILUMGAR_BUTCHER]).mana_pool(mana![4, B]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([WHITE_KNIGHT, WATCHWOLF]),
        ]);
        let [butcher] = game.player(p1).cards_in(HAND).exactly::<1>(SILUMGAR_BUTCHER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(butcher).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.sacrifice([bears])])?;
        assert!(game.target_choice().is_some());

        game.app
            .world_mut()
            .run_system_once(
                move |answers: datalog::Answers,
                      abilities: Query<(Entity, &stack::AbilityOnStack)>| {
                    let (instance, _) = abilities.single().unwrap();
                    let choice = actions::PickChoice {
                        id: TARGET,
                        player: p1.id,
                        source: Some(instance),
                        among: actions::Candidates::Matching {
                            filter: effects::creature(),
                            context: events::AbilityContext {
                                spell_or_ability: instance,
                            },
                            check: actions::CandidateCheck::BecomeTarget,
                        },
                        count: actions::Count::exactly(1),
                        ordered: false,
                    };
                    let listed =
                        datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                    assert!(
                        listed.iter().any(|(entity, legality)| *entity == *knight
                            && matches!(
                                legality,
                                rules::Legality::Illegal(reasons)
                                if reasons.contains(&rules::Why::Restriction(
                                    protection::CANT_BE_TARGETED
                                ))
                            )),
                        "an ability from a black source cannot target the White Knight"
                    );
                    assert!(
                        listed.iter().any(|(entity, legality)| *entity == *wolf
                            && *legality == rules::Legality::Legal),
                        "the same ability can still target an unprotected creature"
                    );
                },
            )
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_player_with_no_creatures_sacrifices_nothing() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]), P2]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;

        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|choice| choice.is_none())
        );
        Ok(())
    }

    #[test]
    fn leyline_of_the_void_exiles_the_sacrificed_creature_that_still_records_did_sacrifice()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([PERILOUS_MYR]),
        ]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        assert!(game.moved(myr).to(EXILE).of(p2));
        assert!(!game.card(myr).is_in(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Sacrifice>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*myr).to_bits()))
        );
        assert!(game.target_choice().is_none());
        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn a_sacrificed_creature_goes_to_its_owners_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]),
            P2.battlefield_owned_by(&P1, [GRIZZLY_BEARS]),
        ]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.player(p2).cards_in(GRAVEYARD).has_no(GRIZZLY_BEARS));
        Ok(())
    }
}

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use vocabulary::logic::event::Event;

/// 701.21a To sacrifice a permanent, its controller moves it from the battlefield directly to its
/// owner’s graveyard. A player can’t sacrifice something that isn’t a permanent, or something
/// that’s a permanent they don’t control. Sacrificing a permanent doesn’t destroy it, so
/// regeneration or other effects that replace destruction can’t affect this action.
///
/// # Notes
///
/// Known gap: `Did<Sacrifice>` is written when this system announces the burial, not when the
/// permanent actually reaches the graveyard. 701.21a To sacrifice a permanent, its controller moves
/// it from the battlefield directly to its owner’s graveyard. A player can’t sacrifice something
/// that isn’t a permanent, or something that’s a permanent they don’t control. Sacrificing a
/// permanent doesn’t destroy it, so regeneration or other effects that replace destruction can’t
/// affect this action. 614.6. If an event is replaced, it never happens. A modified event occurs
/// instead, which may in turn trigger abilities. Note that the modified event may contain
/// instructions that can’t be carried out, in which case the impossible instruction is simply
/// ignored. With Leyline of the Void in play, Leyline’s replacement exiles an opponent’s sacrificed
/// permanent instead of burying it, but a `Did<Sacrifice>` row is still recorded. Awaiting the
/// user’s decision on which CR event the row belongs to.
pub fn r701_21a_sacrifice() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_which_creature,
        sacrifice_chosen_creature,
        Attempt::<events::Sacrifice>::resolved_by(sacrifice_permanent),
    )
        .chain()
}

fn ask_which_creature(
    mut requests: MessageReader<events::sacrifice::SacrificeRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut sacrifices: MessageWriter<Attempt<events::Sacrifice>>,
    players: players::Players,
    answers: rules::Rules,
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
            source: None,
            among: actions::Candidates::Matching {
                filter: effects::creature() & effects::controlled_by(rules::You),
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
        let legal: Vec<Entity> =
            legality::DatalogLegality::pick_candidates(&answers, &choice, choice.player)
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
                }));
            }
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(choice)));
    }
}

fn sacrifice_chosen_creature(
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
        for &permanent in chosen {
            sacrifices.write(Attempt(events::Sacrifice {
                permanent,
                cause: events::Sacrifice::ID,
                player: choice.player,
            }));
        }
    }
}

fn sacrifice_permanent(
    mut sacrifices: MessageReader<Resolve<events::Sacrifice>>,
    mut burials: MessageWriter<Attempt<events::PutIntoGraveyard>>,
    mut did_sacrifices: MessageWriter<Did<events::Sacrifice>>,
    permanents: Query<(), With<cards::OnBattlefield>>,
) {
    for sacrifice in sacrifices.read() {
        if permanents.get(sacrifice.permanent).is_err() {
            continue;
        }
        burials.write(Attempt(events::PutIntoGraveyard {
            object: sacrifice.permanent,
            cause: events::Sacrifice::ID,
        }));
        did_sacrifices.write(Did(**sacrifice));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::events;
    use crate::legality;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};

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
            .run_system_once(move |answers: rules::Rules| {
                let legal: BTreeSet<Entity> =
                    legality::DatalogLegality::pick_candidates(&answers, &choice, choice.player)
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
    #[ignore = "needs a CR 614.6 decision: Did<Sacrifice> is written before Leyline of the Void replaces the burial with exile"]
    fn leyline_of_the_void_exiles_the_sacrificed_creature_that_still_records_did_sacrifice()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIABOLIC_EDICT]).mana_pool(mana![1, B]).battlefield([LEYLINE_OF_THE_VOID]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [edict] = game.player(p1).cards_in(HAND).exactly::<1>(DIABOLIC_EDICT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(edict).targeting(p2).end_turn(), p2.end_turn()])?;

        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(!game.card(bears).is_in(GRAVEYARD).of(p2));
        assert!(
            game.did_rows::<events::Sacrifice>()
                .iter()
                .all(|row| row.value != frogmyr::Value::Entity((*bears).to_bits()))
        );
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

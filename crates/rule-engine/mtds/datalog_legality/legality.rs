use vocabulary::logic::event::Event;

use crate::legality;
use crate::players;
use crate::rules;

pub fn legality<E: Event>(
    answers: &rules::Rules,
    event: &E,
    viewer: players::PlayerId,
) -> Result<Option<rules::Legality>, legality::TranslationError> {
    let facts = legality::DatalogLegality::project_facts(answers, viewer);
    legality::DatalogLegality::legality_with_facts(answers, event, viewer, &facts)
}

#[cfg(test)]
mod tests {
    use super::legality;
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::AZUSA_LOST_BUT_SEEKING;
    use crate::testing::CRUCIBLE_OF_WORLDS;
    use crate::testing::DISPEL;
    use crate::testing::DIVINATION;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::IRON_GOLEM;
    use crate::testing::JUMP;
    use crate::testing::LEYLINE_OF_ANTICIPATION;
    use crate::testing::LIGHTNING_BOLT;
    use crate::testing::LLANOWAR_ELVES;
    use crate::testing::MASTER_OF_THE_FEAST;
    use crate::testing::MIND_ROT;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::RAGING_GOBLIN;
    use crate::testing::SPHINX_OF_THE_SECOND_SUN;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TEST_CALL_TO_ARMS;
    use crate::testing::TEST_EAGER_WALL;
    use crate::testing::TEST_FLYING_REACH;
    use crate::testing::TEST_GROUNDING_MIST;
    use crate::testing::TEST_HASTY_BANNER;
    use crate::testing::TEST_LOW_SKIMMER;
    use crate::testing::TEST_LURE_OF_BATTLE;
    use crate::testing::TEST_RESTLESS_WATCHER;
    use crate::testing::TEST_SILENT_ARBITER;
    use crate::testing::TEST_SKY_COURT;
    use crate::testing::TEST_TAPPED_SENTRY;
    use crate::testing::TEST_TAUNTING_FIELD;
    use crate::testing::TEST_TIMID_FIELD;
    use crate::testing::TEST_WALL_OF_DREAD;
    use crate::testing::TEST_WAR_DRUMS;
    use crate::testing::TUNDRA;
    use crate::testing::TYPHOID_RATS;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;
    use crate::testing::WALL_OF_STONE;
    use crate::testing::WATCHWOLF;
    use crate::testing::WIND_DRAKE;
    use crate::turns;
    use crate::zones;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::App;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let first = players::PlayerId(
            app.world_mut().spawn((players::Player, players::LandsPlayedThisTurn::NONE)).id(),
        );
        let hand = app.world_mut().spawn((zones::ZoneName::Hand, cards::Owner(first))).id();
        let mut state = turns::TurnState::from(turns::Turn {
            number: 1,
            active: first,
            step: turns::Step::PrecombatMain,
        });
        state.priority = turns::Priority::held_by(first);
        app.insert_resource(state);
        let forest = app
            .world_mut()
            .spawn((
                (FOREST.definition)(),
                zones::InZone(hand),
                cards::Owner(first),
            ))
            .id();
        let bears = app
            .world_mut()
            .spawn((
                (GRIZZLY_BEARS.definition)(),
                zones::InZone(hand),
                cards::Owner(first),
            ))
            .id();
        let land_card = rules::Why::Restriction(events::play::NOT_A_LAND_CARD);
        app.world_mut()
            .run_system_once(move |answers: rules::Rules| {
                for (card, expected) in [
                    (forest, rules::Legality::Legal),
                    (bears, rules::Legality::Illegal(vec![land_card])),
                ] {
                    assert_eq!(
                        legality(
                            &answers,
                            &events::Play {
                                card,
                                player: first
                            },
                            first
                        )
                        .unwrap(),
                        Some(expected)
                    );
                }
            })
            .unwrap();

        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [forest_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [bears_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).unwrap();
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        let [bolt_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT).unwrap();
        game.read_rules(|answers, _legal| {
            let first = players::PlayerId(*p1);
            let actual = legality::DatalogLegality::legal_actions(answers, first).unwrap();
            let land_card = rules::Why::Restriction(events::play::NOT_A_LAND_CARD);
            let from_hand_play = rules::Why::Restriction(events::play::NOT_IN_HAND);
            let not_a_land = rules::Why::Restriction(events::cast::NOT_A_LAND);
            let from_hand_cast = rules::Why::Restriction(events::cast::NOT_IN_HAND);
            let illegal_bears_play = rules::Legality::Illegal(vec![land_card]);
            let illegal_bolt_play = rules::Legality::Illegal(vec![land_card, from_hand_play]);
            let illegal_forest_cast = rules::Legality::Illegal(vec![not_a_land]);
            let illegal_bolt_cast = rules::Legality::Illegal(vec![from_hand_cast]);
            assert_eq!(actual.player, Some(first));
            assert_eq!(actual.actions.len(), 8);
            assert_eq!(actual.attackers, Vec::new());
            assert_eq!(actual.blocks, Vec::new());
            for entry in [
                (actions::Action::PassPriority, rules::Legality::Legal),
                (actions::Action::Concede, rules::Legality::Legal),
                (
                    actions::Action::Play(*forest_in_hand),
                    rules::Legality::Legal,
                ),
                (
                    actions::Action::Cast(*bears_in_hand),
                    rules::Legality::Legal,
                ),
                (actions::Action::Cast(*forest_in_hand), illegal_forest_cast),
                (actions::Action::Cast(*bolt_buried), illegal_bolt_cast),
                (actions::Action::Play(*bears_in_hand), illegal_bears_play),
                (actions::Action::Play(*bolt_buried), illegal_bolt_play),
            ] {
                assert!(actual.actions.contains(&entry));
            }
        })
        .unwrap();
    }

    #[test]
    fn oracle_matches_on_a_played_land() {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.play_land(forest)]).unwrap();
        assert!(game.moved(forest).to(BATTLEFIELD).of(p1));
        let [forest_played] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_played,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NO_LAND_PLAYS_LEFT),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE played-land candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_on_a_second_land_in_the_same_turn() {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([FOREST, FOREST, GRIZZLY_BEARS]), P2]);
        let [forest_1, forest_2] = game.player(p1).cards_in(HAND).exactly::<2>(FOREST).unwrap();
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest_1,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.play_land(forest_1)]).unwrap();
        assert!(game.moved(forest_1).to(BATTLEFIELD).of(p1));
        let [forest_played] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_played,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NO_LAND_PLAYS_LEFT),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_2,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NO_LAND_PLAYS_LEFT
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *bears,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NO_LAND_PLAYS_LEFT),
                    ]))
                );
                let hidden = (*forest_2, players::PlayerId(*p2));
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: hidden.0,
                            player: hidden.1
                        },
                        hidden.1
                    ),
                    Ok(None)
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE second-land candidates={candidates}");
        assert_eq!(candidates, 3);
    }
    #[test]
    fn oracle_matches_on_azusa_allowing_two_additional_lands() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AZUSA_LOST_BUT_SEEKING]).hand([FOREST, FOREST, FOREST, FOREST]),
            P2,
        ]);
        let [forest_1, forest_2, forest_3, forest_4] =
            game.player(p1).cards_in(HAND).exactly::<4>(FOREST).unwrap();
        let [azusa] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AZUSA_LOST_BUT_SEEKING).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest_1,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.play_land(forest_1)]).unwrap();
        game.play([p1.play_land(forest_2)]).unwrap();
        game.play([p1.play_land(forest_3)]).unwrap();
        assert!(game.moved(forest_3).to(BATTLEFIELD).of(p1));
        let [played_1, played_2, played_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(FOREST).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                for played in [played_1, played_2, played_3] {
                    assert_eq!(
                        legality::DatalogLegality::legality(
                            answers,
                            &events::Play {
                                card: *played,
                                player: holder
                            },
                            holder,
                        )
                        .unwrap(),
                        Some(rules::Legality::Illegal(vec![
                            rules::Why::Restriction(events::play::NOT_IN_HAND),
                            rules::Why::Restriction(events::play::NO_LAND_PLAYS_LEFT),
                        ]))
                    );
                }
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_4,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NO_LAND_PLAYS_LEFT
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *azusa,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NO_LAND_PLAYS_LEFT),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_4,
                            player: players::PlayerId(*p2)
                        },
                        players::PlayerId(*p2)
                    ),
                    Ok(None)
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE azusa candidates={candidates}");
        assert_eq!(candidates, 5);
    }

    #[test]
    fn oracle_matches_on_a_land_during_an_opponents_turn() {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([FOREST]), P2.active()]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p2.pass_priority()]).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NOT_OWN_TURN
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE opponent-turn candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_on_playing_a_land_from_the_graveyard() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CRUCIBLE_OF_WORLDS]).hand([MIND_ROT, FOREST]).mana_pool(mana![2, B]),
            P2,
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT).unwrap();
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [crucible] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CRUCIBLE_OF_WORLDS).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *mind_rot,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([
            p1.cast(mind_rot).targeting(p1).pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [forest_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(FOREST).unwrap();
        let [mind_rot_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MIND_ROT).unwrap();
        game.play([p1.arrange_graveyard([forest_buried, mind_rot_buried])]).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *mind_rot_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NOT_A_LAND_CARD
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *crucible,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE crucible-graveyard candidates={candidates}");
        assert_eq!(candidates, 3);
    }

    #[test]
    fn oracle_matches_on_a_land_in_the_graveyard_without_crucible() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([MIND_ROT, FOREST]).mana_pool(mana![2, B]), P2]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT).unwrap();
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([
            p1.cast(mind_rot).targeting(p1).pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [forest_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(FOREST).unwrap();
        let [mind_rot_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MIND_ROT).unwrap();
        game.play([p1.arrange_graveyard([forest_buried, mind_rot_buried])]).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NOT_IN_HAND
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *mind_rot_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE graveyard-without-crucible candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_on_an_opponents_graveyard_with_crucible() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CRUCIBLE_OF_WORLDS]).hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.hand([FOREST]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT).unwrap();
        let [forest] = game.player(p2).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *forest,
                        player: players::PlayerId(*p1)
                    },
                    players::PlayerId(*p1)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([
            p1.cast(mind_rot).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        assert!(game.moved(forest).to(GRAVEYARD).of(p2));
        let [crucible] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CRUCIBLE_OF_WORLDS).unwrap();
        let [mind_rot_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MIND_ROT).unwrap();
        let [forest_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(FOREST).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *crucible,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *mind_rot_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::play::NOT_A_LAND_CARD
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NOT_OWNED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE opponent-graveyard candidates={candidates}");
        assert_eq!(candidates, 3);
    }

    #[test]
    fn oracle_matches_on_crucible_during_an_opponents_turn() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CRUCIBLE_OF_WORLDS]).hand([MIND_ROT, FOREST]).mana_pool(mana![2, B]),
            P2,
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT).unwrap();
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Play {
                        card: *mind_rot,
                        player: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([
            p1.cast(mind_rot).targeting(p1).pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        let [forest_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(FOREST).unwrap();
        let [mind_rot_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MIND_ROT).unwrap();
        game.play([p1.arrange_graveyard([forest_buried, mind_rot_buried])]).unwrap();
        game.play([p1.end_turn(), p2.end_turn()]).unwrap();
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [crucible] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CRUCIBLE_OF_WORLDS).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *forest_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NOT_MAIN_PHASE),
                        rules::Why::Restriction(events::play::NOT_OWNED),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *mind_rot_buried,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NOT_MAIN_PHASE),
                        rules::Why::Restriction(events::play::NOT_OWNED),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Play {
                            card: *crucible,
                            player: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::play::NOT_A_LAND_CARD),
                        rules::Why::Restriction(events::play::NOT_IN_HAND),
                        rules::Why::Restriction(events::play::NOT_MAIN_PHASE),
                        rules::Why::Restriction(events::play::NOT_OWNED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE crucible-opponent-turn candidates={candidates}");
        assert_eq!(candidates, 3);
    }

    #[test]
    fn test_usage_cast() {
        let mut app = App::new();
        let first = players::PlayerId(
            app.world_mut().spawn((players::Player, players::LandsPlayedThisTurn::NONE)).id(),
        );
        let hand = app.world_mut().spawn((zones::ZoneName::Hand, cards::Owner(first))).id();
        let mut state = turns::TurnState::from(turns::Turn {
            number: 1,
            active: first,
            step: turns::Step::PrecombatMain,
        });
        state.priority = turns::Priority::held_by(first);
        app.insert_resource(state);
        let bolt = app
            .world_mut()
            .spawn((
                (LIGHTNING_BOLT.definition)(),
                zones::InZone(hand),
                cards::Owner(first),
            ))
            .id();
        app.world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    legality(
                        &answers,
                        &events::Cast {
                            spell: bolt,
                            caster: first
                        },
                        first
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
            })
            .unwrap();
    }

    #[test]
    fn oracle_matches_when_casting_an_instant() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *bolt,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.cast(bolt)]).unwrap();
        assert!(game.stack().has(LIGHTNING_BOLT));
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *bolt_on_stack,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-instant candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_on_an_opponents_turn() {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([DIVINATION]).mana_pool(mana![2, U]), P2.active()]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *divination,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p2.pass_priority()]).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::SORCERY_TIMING
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-opponent-turn candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_while_the_stack_is_not_empty() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, DIVINATION]).mana_pool(mana![R, 2, U]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).unwrap();
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *bolt,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.cast(bolt).targeting(p2)]).unwrap();
        assert!(game.stack().has(LIGHTNING_BOLT));
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *bolt_on_stack,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::SORCERY_TIMING
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination,
                            caster: players::PlayerId(*p2)
                        },
                        players::PlayerId(*p2)
                    ),
                    Ok(None)
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-stack-nonempty candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_land_proposed_as_a_spell() {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *forest,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        let holder = game.priority_player().unwrap_or(players::PlayerId(*p1));
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *forest,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NO_PRIORITY),
                        rules::Why::Restriction(events::cast::NOT_A_LAND),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-land candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_during_combat() {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([DIVINATION]).mana_pool(mana![2, U]), P2]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *divination,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        let holder = game.priority_player().unwrap_or(players::PlayerId(*p1));
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NO_PRIORITY),
                        rules::Why::Restriction(events::cast::SORCERY_TIMING),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-combat candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_on_an_opponents_turn_with_leyline() {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([DIVINATION]).mana_pool(mana![2, U]),
                P2.active(),
            ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        let [leyline] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_ANTICIPATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *divination,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p2.pass_priority()]).unwrap();
        game.play([p1.cast(divination)]).unwrap();
        assert!(game.stack().has(DIVINATION));
        let [divination_on_stack] = game.stack().exactly::<1>(DIVINATION).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *leyline,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination_on_stack,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-leyline-opponent-turn candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_during_combat_with_leyline() {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([DIVINATION]).mana_pool(mana![2, U]),
                P2,
            ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        let [leyline] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_ANTICIPATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *divination,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.cast(divination)]).unwrap();
        assert!(game.stack().has(DIVINATION));
        let [divination_on_stack] = game.stack().exactly::<1>(DIVINATION).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *leyline,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination_on_stack,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::NOT_IN_HAND
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-leyline-combat candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_sorcery_while_the_stack_is_not_empty_with_leyline() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LEYLINE_OF_ANTICIPATION])
                .hand([LIGHTNING_BOLT, DIVINATION])
                .mana_pool(mana![R, 2, U]),
            P2.hand([DISPEL]).mana_pool(mana![U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT).unwrap();
        let [dispel] = game.player(p2).cards_in(HAND).exactly::<1>(DISPEL).unwrap();
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        let [leyline] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_ANTICIPATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *bolt,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *dispel,
                        caster: players::PlayerId(*p1)
                    },
                    players::PlayerId(*p1)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.cast(bolt).targeting(p2).pass_priority()]).unwrap();
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT).unwrap();
        game.play([p2.cast(dispel).targeting(bolt_on_stack)]).unwrap();
        game.play([p2.pass_priority(), p1.cast(divination)]).unwrap();
        assert!(game.stack().has(DIVINATION));
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT).unwrap();
        let [dispel_on_stack] = game.stack().exactly::<1>(DISPEL).unwrap();
        let [divination_on_stack] = game.stack().exactly::<1>(DIVINATION).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                for spell in [leyline, bolt_on_stack, divination_on_stack] {
                    assert_eq!(
                        legality::DatalogLegality::legality(
                            answers,
                            &events::Cast {
                                spell: *spell,
                                caster: holder
                            },
                            holder,
                        )
                        .unwrap(),
                        Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                            events::cast::NOT_IN_HAND
                        )]))
                    );
                }
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *dispel_on_stack,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NOT_IN_HAND),
                        rules::Why::Restriction(events::cast::NOT_OWNED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-leyline-stack candidates={candidates}");
        assert_eq!(candidates, 4);
    }

    #[test]
    fn oracle_matches_for_an_opponents_sorcery_with_leyline() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LEYLINE_OF_ANTICIPATION]),
            P2.hand([DIVINATION]).mana_pool(mana![2, U]),
        ]);
        let [divination] = game.player(p2).cards_in(HAND).exactly::<1>(DIVINATION).unwrap();
        let [leyline] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_ANTICIPATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *divination,
                        caster: players::PlayerId(*p1)
                    },
                    players::PlayerId(*p1)
                ),
                Ok(None)
            );
        })
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let holder = game.priority_player().unwrap();
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *leyline,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NOT_IN_HAND),
                        rules::Why::Restriction(events::cast::NOT_OWNED),
                        rules::Why::Restriction(events::cast::SORCERY_TIMING),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *divination,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::cast::SORCERY_TIMING
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-leyline-opponent candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_land_with_leyline_of_anticipation() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [leyline] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEYLINE_OF_ANTICIPATION).unwrap();
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality::DatalogLegality::legality(
                    answers,
                    &events::Cast {
                        spell: *forest,
                        caster: players::PlayerId(*p2)
                    },
                    players::PlayerId(*p2)
                ),
                Ok(None)
            );
        })
        .unwrap();
        let holder = game.priority_player().unwrap_or(players::PlayerId(*p1));
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *leyline,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NO_PRIORITY),
                        rules::Why::Restriction(events::cast::NOT_IN_HAND),
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Cast {
                            spell: *forest,
                            caster: holder
                        },
                        holder,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::cast::NO_PRIORITY),
                        rules::Why::Restriction(events::cast::NOT_A_LAND),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, holder).len()
            })
            .unwrap();
        eprintln!("ORACLE cast-land-leyline candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn test_usage_attack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [foe_bears] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority()?;
        let viewer = players::PlayerId(*p1);
        let other = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::attack::NOT_A_CREATURE);
        let controls = rules::Why::Restriction(events::attack::NOT_CONTROLLED);
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality(
                    answers,
                    &events::Attack {
                        attacker: *bears,
                        player: other,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Legal)
            );
            assert_eq!(
                legality(
                    answers,
                    &events::Attack {
                        attacker: *foe_bears,
                        player: other,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Illegal(vec![controls]))
            );
            assert_eq!(
                legality(
                    answers,
                    &events::Attack {
                        attacker: *forest,
                        player: other,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Illegal(vec![creature, controls]))
            );
            assert_eq!(
                legality(
                    answers,
                    &events::Attack {
                        attacker: *forest,
                        player: other,
                    },
                    other
                ),
                Ok(None)
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn oracle_matches_for_a_creature_controlled_by_the_opponent() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_1,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_2,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_CONTROLLED
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-opponent-creature candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_noncreature_permanent() {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TUNDRA]), P2]);
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *tundra,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_A_CREATURE
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-noncreature candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_tapped_creature() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_1,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::TAPPED
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_2,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_CONTROLLED
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-tapped candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_creature_that_entered_this_turn() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([WALKING_CORPSE]).mana_pool(mana![1, B]), P2]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::SUMMONING_SICK
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-summoning-sick candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_creature_with_defender() {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([WALL_OF_STONE]), P2]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *wall,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        keywords::defender::CANT_ATTACK
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-defender candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_haste_waiving_only_its_own_creature() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RAGING_GOBLIN, WALKING_CORPSE]).mana_pool(mana![1, R, B]),
            P2,
        ]);
        let [goblin] = game.player(p1).cards_in(HAND).exactly::<1>(RAGING_GOBLIN).unwrap();
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(goblin).pass_priority(), p2.pass_priority()]).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [goblin_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *goblin_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::SUMMONING_SICK
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-haste candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_creature_that_must_attack() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([MASTER_OF_THE_FEAST, GRIZZLY_BEARS]), P2]);
        let [feast] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MASTER_OF_THE_FEAST).unwrap();
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *feast,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-must-attack candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_static_haste_grant() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_HASTY_BANNER]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [banner] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_HASTY_BANNER).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *banner,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_A_CREATURE
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-hasty-banner candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_static_defender_loss() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WALL_OF_STONE]),
            P2.battlefield([TEST_WALL_OF_DREAD]),
        ]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE).unwrap();
        let [dread] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_WALL_OF_DREAD).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *wall,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *dread,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::attack::NOT_A_CREATURE),
                        rules::Why::Restriction(events::attack::NOT_CONTROLLED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-defender-loss candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_attack_as_though_it_had_haste() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_BATTLE_FERVOR]).hand([WALKING_CORPSE]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [fervor] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_BATTLE_FERVOR).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *fervor,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_A_CREATURE
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-as-though-haste candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_static_must_attack_grant() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([TEST_WAR_DRUMS, GRIZZLY_BEARS]), P2]);
        let [drums] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_WAR_DRUMS).unwrap();
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *drums,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_A_CREATURE
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-war-drums candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_static_must_attack_rule_answer() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([TEST_CALL_TO_ARMS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [arms] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_CALL_TO_ARMS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *arms,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::attack::NOT_A_CREATURE),
                        rules::Why::Restriction(events::attack::NOT_CONTROLLED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-call-to-arms candidates={candidates}");
        assert_eq!(candidates, 2);
    }

    #[test]
    fn oracle_matches_for_a_creature_that_waives_untapped() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield_tapped([TEST_RESTLESS_WATCHER]), P2]);
        let [watcher] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_RESTLESS_WATCHER).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *watcher,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-restless-watcher candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_for_a_creature_that_waives_defender() {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_EAGER_WALL]), P2]);
        let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_EAGER_WALL).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *wall,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-eager-wall candidates={candidates}");
        assert_eq!(candidates, 1);
    }

    #[test]
    fn oracle_matches_when_a_declaration_cap_leaves_each_attack_legal() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2.battlefield([TEST_SILENT_ARBITER]),
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS).unwrap();
        let [arbiter] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_SILENT_ARBITER).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])
        .unwrap();
        let viewer = players::PlayerId(*p1);
        let candidates = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_1,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *bears_2,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *arbiter,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::NOT_CONTROLLED
                    )]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-silent-arbiter candidates={candidates}");
        assert_eq!(candidates, 3);
    }

    #[test]
    fn oracle_matches_as_summoning_sickness_lifts() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WALKING_CORPSE])
                .mana_pool(mana![1, B])
                .battlefield([SPHINX_OF_THE_SECOND_SUN]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE).unwrap();
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()]).unwrap();
        let [corpse_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE).unwrap();
        let [sphinx] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN).unwrap();
        let viewer = players::PlayerId(*p1);
        let sick = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::attack::SUMMONING_SICK
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *sphinx,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-sickness-sick candidates={sick}");
        assert_eq!(sick, 2);
        game.play([p1.end_turn(), p2.end_turn()]).unwrap();
        game.play([p2.end_turn(), p1.end_turn()]).unwrap();
        game.play([p1.pass_to(turns::Step::Upkeep)]).unwrap();
        let lifted = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *corpse_on_battlefield,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::Attack {
                            attacker: *sphinx,
                            player: viewer
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE attack-sickness-lifted candidates={lifted}");
        assert_eq!(lifted, 2);
    }

    #[test]
    fn test_usage_declare_blocker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST]).battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.pass_priority()?;
        let viewer = players::PlayerId(*p1);
        let other = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let controls = rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED);
        game.read_rules(|answers, _legal| {
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *bears_1,
                        attacker: *bears_2,
                        player: viewer,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Legal)
            );
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *bears_2,
                        attacker: *bears_1,
                        player: viewer,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Illegal(vec![controls]))
            );
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *bears_1,
                        attacker: *bears_2,
                        player: other,
                    },
                    other
                )
                .unwrap(),
                Some(rules::Legality::Illegal(vec![controls]))
            );
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *forest,
                        attacker: *bears_2,
                        player: viewer,
                    },
                    viewer
                )
                .unwrap(),
                Some(rules::Legality::Illegal(vec![creature, controls]))
            );
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *forest,
                        attacker: *bears_2,
                        player: other,
                    },
                    other
                ),
                Ok(None)
            );
            assert_eq!(
                legality(
                    answers,
                    &events::DeclareBlocker {
                        blocker: *bears_2,
                        attacker: *forest,
                        player: other,
                    },
                    other
                ),
                Ok(None)
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn oracle_matches_for_a_tapped_blocker() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![untapped]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-tapped-blocker candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_a_tapped_sentry_waiving_untapped() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield_tapped([TEST_TAPPED_SENTRY]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [sentry] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_TAPPED_SENTRY).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *sentry,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-tapped-sentry candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_a_non_attacking_attacker() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_2,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_1,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::declare_blocker::NOT_CONTROLLED
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-non-attacking candidates={pairs}");
        assert_eq!(pairs, 3);
    }

    #[test]
    fn oracle_matches_for_flying_evasion() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drake]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let blockers = rules::Why::Restriction(keywords::flying::BLOCKERS);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *drake,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![blockers]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *drake,
                            attacker: *drake,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-flying candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_flying_reach_evasion() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_FLYING_REACH]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [skimmer] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_FLYING_REACH).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([skimmer]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let blockers = rules::Why::Restriction(keywords::flying::BLOCKERS);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *skimmer,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![blockers]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *skimmer,
                            attacker: *skimmer,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-flying-reach candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_jump_granting_flying() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS, TUNDRA]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP).unwrap();
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([
            p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue)))
                .cast(jump)
                .targeting(bears_1)
                .pass_priority(),
            p2.pass_priority(),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let blockers = rules::Why::Restriction(keywords::flying::BLOCKERS);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_2,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![blockers]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_1,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *tundra,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        creature,
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                        blockers,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-jump candidates={pairs}");
        assert_eq!(pairs, 4);
    }

    #[test]
    fn oracle_matches_for_a_creature_that_must_block() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([IRON_GOLEM]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [golem] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(IRON_GOLEM).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *golem,
                            attacker: *bears,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *bears,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-must-block candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_a_static_must_block_grant() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, TEST_TAUNTING_FIELD]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [field] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_TAUNTING_FIELD).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_2,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_1,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *field,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        creature,
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-taunting-field candidates={pairs}");
        assert_eq!(pairs, 3);
    }

    #[test]
    fn oracle_matches_for_a_static_must_block_rule_answer() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, TEST_LURE_OF_BATTLE]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [lure] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LURE_OF_BATTLE).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_2,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_1,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *lure,
                            attacker: *bears_1,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        creature,
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-lure-of-battle candidates={pairs}");
        assert_eq!(pairs, 3);
    }

    #[test]
    fn oracle_matches_for_flying_loss() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WIND_DRAKE]),
            P2.battlefield([GRIZZLY_BEARS, TEST_GROUNDING_MIST]),
        ]);
        let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [mist] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_GROUNDING_MIST).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drake]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *drake,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *drake,
                            attacker: *drake,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *mist,
                            attacker: *drake,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![creature]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-grounding-mist candidates={pairs}");
        assert_eq!(pairs, 3);
    }

    #[test]
    fn oracle_matches_for_timid_field() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS, WATCHWOLF, TEST_TIMID_FIELD]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [wolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF).unwrap();
        let [field] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_TIMID_FIELD).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let timid = rules::Why::Restriction(
            TEST_TIMID_FIELD.restriction::<events::DeclareBlocker>().unwrap(),
        );
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![timid]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *wolf,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *field,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![creature]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                        timid,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-timid-field candidates={pairs}");
        assert_eq!(pairs, 4);
    }

    #[test]
    fn oracle_matches_for_sky_court() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([WIND_DRAKE, GRIZZLY_BEARS, TEST_SKY_COURT]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [court] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_SKY_COURT).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let creature = rules::Why::Restriction(events::declare_blocker::NOT_A_CREATURE);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let court_id = rules::Why::Restriction(
            TEST_SKY_COURT.restriction::<events::DeclareBlocker>().unwrap(),
        );
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *drake,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![court_id]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *court,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![creature]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-sky-court candidates={pairs}");
        assert_eq!(pairs, 4);
    }

    #[test]
    fn oracle_matches_for_low_skimmer_waiving_flying() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_LOW_SKIMMER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [skimmer] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LOW_SKIMMER).unwrap();
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([skimmer]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears,
                            attacker: *skimmer,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *skimmer,
                            attacker: *skimmer,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-low-skimmer candidates={pairs}");
        assert_eq!(pairs, 2);
    }

    #[test]
    fn oracle_matches_for_a_blocker_controlled_by_the_attacker() {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS).unwrap();
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])
        .unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])
        .unwrap();
        game.play([p1.pass_priority()]).unwrap();
        let viewer = players::PlayerId(*p2);
        let untapped = rules::Why::Restriction(events::declare_blocker::TAPPED);
        let pairs = game
            .read_rules(|answers, _legal| {
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_2,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Legal)
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *bears_1,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::declare_blocker::NOT_CONTROLLED
                    )]))
                );
                assert_eq!(
                    legality::DatalogLegality::legality(
                        answers,
                        &events::DeclareBlocker {
                            blocker: *rats,
                            attacker: *rats,
                            player: viewer,
                        },
                        viewer,
                    )
                    .unwrap(),
                    Some(rules::Legality::Illegal(vec![
                        rules::Why::Restriction(events::declare_blocker::NOT_CONTROLLED),
                        untapped,
                    ]))
                );
                legality::DatalogLegality::visible_entities(answers, viewer).len()
            })
            .unwrap();
        eprintln!("ORACLE block-not-yours candidates={pairs}");
        assert_eq!(pairs, 3);
    }

    #[test]
    fn activate_602_5a_is_decided_by_the_cached_datalog_program() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([LLANOWAR_ELVES]),
            P2.battlefield([WIND_DRAKE]),
        ]);
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([
            p1.activate_ability(forest.ability()).cast(elf).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert!(game.has::<cards::SummoningSick>(elf));
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let ruleset = answers.rulesets.iter().next().unwrap();
            assert!(ruleset.revision > 0);
            let sick_with_tap = events::Activate {
                permanent: *elf,
                player: viewer,
                permanent_symbols: 1,
                ability: 0,
            };
            let sick_without_tap = events::Activate {
                permanent: *elf,
                player: viewer,
                permanent_symbols: 0,
                ability: 0,
            };
            assert_eq!(
                legality::DatalogLegality::build_program(answers, &sick_with_tap).unwrap(),
                ruleset.program_for(*events::Activate::ID),
                "a compiled ruleset takes the cached Activate program"
            );
            let restriction = rules::Why::Restriction(events::activate::SUMMONING_SICK);
            assert_eq!(
                legality(answers, &sick_with_tap, viewer).unwrap(),
                Some(rules::Legality::Illegal(vec![restriction]))
            );
            assert_eq!(
                legality(answers, &sick_without_tap, viewer).unwrap(),
                Some(rules::Legality::Legal)
            );
            assert!(!answers.legal(&sick_with_tap) && answers.legal(&sick_without_tap));
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn haste_waives_602_5a_for_datalog_activations() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, TEST_HASTY_BANNER]).hand([LLANOWAR_ELVES]),
            P2.battlefield([WIND_DRAKE]),
        ]);
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([
            p1.activate_ability(forest.ability()).cast(elf).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        assert!(game.has::<cards::SummoningSick>(elf));
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Activate {
                permanent: *elf,
                player: viewer,
                permanent_symbols: 1,
                ability: 0,
            };
            assert_eq!(
                legality(answers, &event, viewer).unwrap(),
                Some(rules::Legality::Legal)
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn activate_602_5a_in_the_uncached_datalog_program() {
        let mut app = App::new();
        let player = players::PlayerId(
            app.world_mut().spawn((players::Player, players::LandsPlayedThisTurn::NONE)).id(),
        );
        let battlefield =
            app.world_mut().spawn((zones::ZoneName::Battlefield, cards::Owner(player))).id();
        let elf = app
            .world_mut()
            .spawn((
                (LLANOWAR_ELVES.definition)(),
                cards::Creature,
                cards::SummoningSick,
                cards::Controller(player),
                cards::OnBattlefield,
                zones::InZone(battlefield),
            ))
            .id();
        let goblin = app
            .world_mut()
            .spawn((
                (RAGING_GOBLIN.definition)(),
                cards::Creature,
                cards::SummoningSick,
                cards::Controller(player),
                cards::OnBattlefield,
                zones::InZone(battlefield),
            ))
            .id();
        let mut state = turns::TurnState::from(turns::Turn {
            number: 1,
            active: player,
            step: turns::Step::PrecombatMain,
        });
        state.priority = turns::Priority::held_by(player);
        app.insert_resource(state);
        app.world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(answers.rulesets.is_empty());
                let with_tap = events::Activate {
                    permanent: elf,
                    player,
                    permanent_symbols: 1,
                    ability: 0,
                };
                let without_tap = events::Activate {
                    permanent: elf,
                    player,
                    permanent_symbols: 0,
                    ability: 0,
                };
                assert_eq!(
                    legality(&answers, &with_tap, player).unwrap(),
                    Some(rules::Legality::Illegal(vec![rules::Why::Restriction(
                        events::activate::SUMMONING_SICK
                    )]))
                );
                assert_eq!(
                    legality(&answers, &without_tap, player).unwrap(),
                    Some(rules::Legality::Legal)
                );
                let hasty = events::Activate {
                    permanent: goblin,
                    player,
                    permanent_symbols: 1,
                    ability: 0,
                };
                assert_eq!(
                    legality(&answers, &hasty, player).unwrap(),
                    Some(rules::Legality::Legal),
                    "702.10c: haste's printed keyword waives 602.5a without a compiled ruleset"
                );
            })
            .unwrap();
    }
}

use crate::magic_match;
use crate::{MagicMatch, MatchError};

pub fn take(
    game: &mut MagicMatch,
    seat: u32,
    revision: u64,
    moves: &[u32],
    amounts: &[u32],
) -> Result<(), MatchError> {
    if seat > 1 {
        return Err(MatchError::WrongSeat);
    }
    if revision != game.revision {
        return Err(MatchError::StaleRevision);
    }
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let mut seen: Vec<u32> = Vec::new();
    let mut selected: Vec<magic_match::OfferedMove> = Vec::new();
    for number in moves {
        if seen.contains(number) {
            return Err(MatchError::ContradictoryMoves);
        }
        seen.push(*number);
        let found = game
            .offered
            .get(seat_index)
            .ok_or(MatchError::WrongSeat)?
            .iter()
            .find(|candidate| candidate.number == *number)
            .ok_or(MatchError::UnknownMove)?
            .clone();
        if found.seat != seat {
            return Err(MatchError::NotYourMove);
        }
        selected.push(found);
    }
    bevy::log::debug!(seat, revision, ?selected, "take: the engine performs it");
    let result = game.perform_selected(seat, amounts, &selected);
    bevy::log::debug!(seat, refused = ?result.as_ref().err(), "take: performed");
    game.revision = game.revision.saturating_add(1);
    game.offered = [Vec::new(), Vec::new()];
    if result.is_ok() {
        game.settle();
    }
    bevy::log::debug!(seat, revision = game.revision, "take: settled");
    result
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch, MoveKind};

    use super::take;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let seat = game.starting_seat;
        let view = game.view(seat);
        let pass = view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .expect("a pass move")
            .number;
        assert_eq!(
            take(&mut game, seat, view.revision + 1, &[pass], &[]),
            Err(crate::MatchError::StaleRevision),
            "a view made for another revision is refused"
        );
        assert_eq!(
            take(&mut game, seat, view.revision, &[900], &[]),
            Err(crate::MatchError::UnknownMove)
        );
        assert_eq!(
            take(&mut game, seat, view.revision, &[pass, pass], &[]),
            Err(crate::MatchError::ContradictoryMoves)
        );
        take(&mut game, seat, view.revision, &[pass], &[]).expect("passing is accepted");
        assert!(game.view(seat).revision > view.revision);
    }

    #[test]
    fn conceding_from_the_seat_that_is_not_asked_ends_the_game() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let other = 1 - game.starting_seat;
        let view = game.view(other);
        assert_eq!(view.moves.len(), 1);
        let concede = view.moves[0].number;
        take(&mut game, other, view.revision, &[concede], &[]).expect("conceding is accepted");
        let after = game.view(other);
        assert!(after.is_game_over, "the game ended: {after:?}");
        assert_eq!(after.winner_seat, Some(game.starting_seat));
    }

    #[test]
    fn a_scripted_game_by_numbers_alone_plays_a_land_casts_a_spell_with_a_target_and_a_creature() {
        use crate::{EngineHost, GameFormat, MagicMatch};
        use verdigris_rule_engine::testing::{
            CHILD_OF_NIGHT, COLOSSAL_DREADMAW, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LIGHTNING_BOLT,
            MOUNTAIN, MockGame, P1, P2,
        };
        let (game_engine, players) = MockGame::new([
            P1.battlefield([FOREST, FOREST, COLOSSAL_DREADMAW]).hand([
                MOUNTAIN,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ]),
            P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, CHILD_OF_NIGHT]).life(6),
        ]);
        let mut game = MagicMatch::new(
            GameFormat::OneVsOne,
            &["Green-Red".to_owned(), "Blue-Black".to_owned()],
            7,
        )
        .expect("a ready game");
        game.host = EngineHost {
            game: game_engine,
            players,
        };
        game.starting_seat = 0;
        game.auto_pass = [false, false];
        game.host.game.tick();
        let take_text = |game: &mut MagicMatch, seat: u32, text: &str| {
            let view = game.view(seat);
            if let Some(candidate) =
                view.moves.iter().find(|candidate| candidate.text.contains(text))
            {
                game.take(seat, view.revision, &[candidate.number], &[]).expect("accepted");
            } else if text == "Pass" {
                game.take(seat, view.revision, &[], &[]).expect("declaring none");
            } else {
                panic!("no move containing {text:?} in {:?}", view.moves);
            }
        };
        take_text(&mut game, 0, "Play Mountain");
        take_text(&mut game, 0, "Cast Lightning Bolt");
        take_text(&mut game, 0, "Child of Night");
        take_text(&mut game, 0, "Pass");
        take_text(&mut game, 1, "Pass");
        take_text(&mut game, 0, "Cast Grizzly Bears");
        take_text(&mut game, 0, "Pass");
        take_text(&mut game, 1, "Pass");
        let view = game.view(0);
        assert!(
            view.players[1]
                .graveyard
                .iter()
                .any(|card| card.name.as_deref() == Some("Child of Night"))
                && view.players[0]
                    .battlefield
                    .iter()
                    .any(|card| card.name.as_deref() == Some("Grizzly Bears"))
        );
    }
    #[test]
    fn a_scripted_game_by_numbers_alone_buries_two_blockers_with_divided_damage() {
        use crate::{EngineHost, GameFormat, MagicMatch, View};
        use bevy::prelude::Entity;
        use verdigris_rule_engine::actions;
        use verdigris_rule_engine::testing::{
            COLOSSAL_DREADMAW, GIANT_SPIDER, GRIZZLY_BEARS, MockGame, P1, P2,
        };
        use verdigris_rule_engine::turns::Step;
        let (game_engine, players) = MockGame::new([
            P1.battlefield([COLOSSAL_DREADMAW]),
            P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS]).life(6),
        ]);
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        game.host = EngineHost {
            game: game_engine,
            players,
        };
        game.auto_pass = [false, false];
        let find = |view: &View, text: &str| {
            view.moves
                .iter()
                .find(|candidate| candidate.text.contains(text))
                .unwrap_or_else(|| panic!("no move containing {text:?} in {:?}", view.moves))
                .number
        };
        let take_text = |game: &mut MagicMatch, seat: u32, text: &str| {
            let view = game.view(seat);
            if let Some(candidate) =
                view.moves.iter().find(|candidate| candidate.text.contains(text))
            {
                game.take(seat, view.revision, &[candidate.number], &[]).expect("accepted");
            } else if text == "Pass" {
                game.take(seat, view.revision, &[], &[]).expect("declaring none");
            } else {
                panic!("no move containing {text:?} in {:?}", view.moves);
            }
        };
        let advance = |game: &mut MagicMatch, done: &dyn Fn(&View) -> bool| {
            for _ in 0..80 {
                let view = game.view(0);
                if done(&view) {
                    return;
                }
                if let Some(choice) = game.host.game.pending_choice() {
                    let chooser_seat = game
                        .host
                        .players
                        .iter()
                        .position(|player| Entity::from(*player) == *choice.player())
                        .map_or(0, |position| u32::try_from(position).unwrap_or(0));
                    let wanted = match &choice {
                        actions::Choice::Pick(pick) => pick.count.min,
                        actions::Choice::Modes(modes) => modes.count.min,
                        _ => 0,
                    };
                    let choice_view = game.view(chooser_seat);
                    let numbers: Vec<u32> = choice_view
                        .moves
                        .iter()
                        .filter(|candidate| candidate.kind != MoveKind::Concede)
                        .take(usize::try_from(wanted).unwrap_or(0))
                        .map(|candidate| candidate.number)
                        .collect();
                    game.take(chooser_seat, choice_view.revision, &numbers, &[])
                        .expect("answering the choice");
                } else if view.priority_seat.is_some() {
                    take_text(game, view.priority_seat.unwrap_or(0), "Pass");
                } else {
                    take_text(game, view.active_seat, "Pass");
                }
            }
            panic!("advance timed out at {:?}", game.view(0));
        };
        advance(&mut game, &|view: &View| {
            view.step == Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        take_text(&mut game, 0, "Attack");
        advance(&mut game, &|view: &View| {
            view.step == Step::DeclareBlockers && view.priority_seat == Some(1)
        });
        let view = game.view(1);
        let spider = find(&view, "with Giant Spider");
        let bears = find(&view, "with Grizzly Bears");
        take(&mut game, 1, view.revision, &[spider, bears], &[]).expect("declaring blockers");
        assert!(!game.view(1).moves.iter().any(|made| made.text.contains("with Giant Spider")));
        find(&game.view(1), "Pass");
        advance(&mut game, &|view: &View| view.question.is_some());
        let view = game.view(0);
        let numbers = vec![
            find(&view, "damage to Giant Spider"),
            find(&view, "damage to Grizzly Bears"),
        ];
        take(&mut game, 0, view.revision, &numbers, &[4, 2]).expect("dividing combat damage");
        advance(&mut game, &|view: &View| view.step == Step::PostcombatMain);
        let names: Vec<String> =
            game.view(0).players[1].graveyard.iter().filter_map(|card| card.name.clone()).collect();
        assert!(
            names.contains(&"Giant Spider".to_owned())
                && names.contains(&"Grizzly Bears".to_owned())
        );
    }
    #[test]
    fn a_scripted_game_by_numbers_alone_is_won_by_the_unblocked_dreadmaw() {
        use crate::{EngineHost, GameFormat, MagicMatch, View};
        use verdigris_rule_engine::testing::{COLOSSAL_DREADMAW, MockGame, P1, P2};
        use verdigris_rule_engine::turns;
        let (game_engine, players) =
            MockGame::new([P1.battlefield([COLOSSAL_DREADMAW]), P2.life(6)]);
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        game.host = EngineHost {
            game: game_engine,
            players,
        };
        game.auto_pass = [false, false];
        game.host.game.tick();
        let take_text = |game: &mut MagicMatch, seat: u32, text: &str| {
            let view = game.view(seat);
            match view.moves.iter().find(|candidate| candidate.text.contains(text)) {
                Some(candidate) => {
                    let number = candidate.number;
                    game.take(seat, view.revision, &[number], &[]).expect("the move is accepted");
                }
                None if text == "Pass" => {
                    game.take(seat, view.revision, &[], &[]).expect("declaring none");
                }
                None => panic!("no move containing {text:?} in {:?}", view.moves),
            }
        };
        let advance = |game: &mut MagicMatch, done: &dyn Fn(&View) -> bool| {
            for _ in 0..80 {
                let view = game.view(0);
                if done(&view) {
                    return;
                }
                if view.priority_seat.is_some() {
                    take_text(game, view.priority_seat.unwrap_or(0), "Pass");
                } else {
                    take_text(game, view.active_seat, "Pass");
                }
            }
            panic!("advance timed out at {:?}", game.view(0));
        };
        advance(&mut game, &|view: &View| {
            view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        take_text(&mut game, 0, "Attack");
        advance(&mut game, &|view: &View| view.is_game_over);
        let view = game.view(0);
        assert!(view.is_game_over && view.winner_seat == Some(0));
    }
    #[test]
    #[ignore = "known bug: two blocked trample attackers cannot both assign excess damage to the defending player (MagicMatch choice_action refuses the duplicate target, and the engine assigned_damage seen.insert refuses it too); expected: CR 702.19b \"any excess damage is assigned as its controller chooses among those blocking creatures and the player, planeswalker, or battle the creature is attacking\" and CR 510.1c on assigning each creature's combat damage; fix: sum assignments per (source, target) in the engine and merge duplicate targets in choice_action"]
    fn two_blocked_trample_attackers_can_both_assign_excess_to_the_defending_player() {
        use crate::magic_match::{OfferedMove, PreparedMove};
        use crate::{EngineHost, GameFormat, MagicMatch};
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::testing::{COLOSSAL_DREADMAW, GIANT_SPIDER, MockGame, P1, P2};
        use verdigris_rule_engine::turns;
        let (mut engine, players) = MockGame::new([
            P1.battlefield([COLOSSAL_DREADMAW, COLOSSAL_DREADMAW]),
            P2.battlefield([GIANT_SPIDER, GIANT_SPIDER]),
        ]);
        let [p1, p2] = players;
        let [first, second] = engine
            .player(p1)
            .cards_in(BATTLEFIELD)
            .exactly::<2>(COLOSSAL_DREADMAW)
            .expect("two Dreadmaws");
        let [spider_one, spider_two] = engine
            .player(p2)
            .cards_in(BATTLEFIELD)
            .exactly::<2>(GIANT_SPIDER)
            .expect("two Spiders");
        let _ = engine.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([first, second]),
        ]);
        let _ = engine.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(spider_one, first), (spider_two, second)]),
        ]);
        let _ = engine.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ]);
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let both_to_the_player = |number: u32, source: bevy::prelude::Entity| OfferedMove {
            number,
            seat: 0,
            prepared: PreparedMove::Damage {
                source,
                target: p2.into(),
            },
            kind: MoveKind::Damage,
        };
        let selected = vec![
            both_to_the_player(0, first.into()),
            both_to_the_player(1, second.into()),
        ];
        assert!(
            game.choice_action("damage", &[2, 2], &selected).is_ok(),
            "MagicMatch accepts both excesses to the defending player"
        );
        let engine_result = engine.play([p1.assign_combat_damage([
            (spider_one.into(), 4),
            (p2.into(), 2),
            (spider_two.into(), 4),
            (p2.into(), 2),
        ])]);
        assert!(
            engine_result.is_ok(),
            "the engine accepts both excesses to the defending player: {engine_result:?}"
        );
        game.host = EngineHost {
            game: engine,
            players,
        };
        game.auto_pass = [false, false];
        let view = game.view(0);
        let (mut numbers, mut amounts): (Vec<u32>, Vec<u32>) = (Vec::new(), Vec::new());
        for candidate in &view.moves {
            if candidate.kind == MoveKind::Damage && candidate.damage_receiver_card.is_some() {
                numbers.push(candidate.number);
                amounts.push(4);
            }
        }
        for candidate in &view.moves {
            if candidate.kind == MoveKind::Damage && candidate.damage_receiver_player == Some(1) {
                numbers.push(candidate.number);
                amounts.push(2);
            }
        }
        assert_eq!(numbers.len(), 4, "blockers and players: {:?}", view.moves);
        game.take(0, view.revision, &numbers, &amounts)
            .expect("both trample attackers assign excess to the defending player");
    }
}

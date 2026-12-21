use crate::events;
use crate::{HAND, LIBRARY};
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, Res};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::players;
use crate::rules;
use crate::turns;
use crate::zones;

/// 121.1. A player draws a card by putting the top card of their library into their hand. This is
/// done as a turn-based action during each player’s draw step. It may also be done as part of a
/// cost or effect of a spell or ability.
///
/// 121.2. Cards may only be drawn one at a time. If a player is instructed to draw multiple cards,
/// that player performs that many individual card draws.
///
/// # See also
///
/// 121.2a An instruction to draw multiple cards can be modified by replacement effects that refer
/// to the number of cards drawn. This modification occurs before considering any of the individual
/// card draws. See rule 616.1g.
///
/// 121.2b Some effects say that a player can’t draw more than one card each turn. Such an effect
/// applies to individual card draws. Instructions to draw multiple cards may still be partially
/// carried out. However, if an effect offers the player a choice to draw multiple cards, the
/// affected player can’t choose to do so. Similarly, the player can’t pay a cost that includes
/// drawing multiple cards.
///
/// 121.2c If more than one player is instructed to draw cards, the active player performs all of
/// their draws first, then each other player in turn order does the same.
///
/// # Notes
///
/// The top card of a library is the first card in its `ZoneContents`, and `MockGameBuilder` lists a
/// library top first.
///
/// The choice and cost clauses of 121.2b are not yet expressible: no card offers a choice to draw
/// multiple cards and no cost includes drawing multiple cards, so neither is enforced.
///
/// A multi-card instruction is first offered only to replacements that refer to the number of
/// cards drawn (Test Painful Lessons), as 121.2a requires. With none applicable, the pipeline
/// splits it into one-card draws and offers each draw to the per-card replacements, so Thought
/// Reflection applies once to each individual draw (614.5, 616.1g). The performer writes
/// one `Did<Draw>` per card actually drawn.
pub fn r121_1_r121_2_draw(
    mut draws: MessageReader<Resolve<events::Draw>>,
    mut attempted: MessageWriter<Attempt<events::DrawFromEmptyLibrary>>,
    mut did_draws: MessageWriter<Did<events::Draw>>,
    mut commands: Commands,
    state: Res<turns::TurnState>,
    answers: rules::Rules,
    zones: zones::ZoneLookup,
    zone_contents: Query<&zones::ZoneContents>,
    cards: Query<(&cards::CardDefinition, &cards::Owner, Has<cards::Token>)>,
) {
    let mut individual_draws: Vec<(events::Draw, u32)> = Vec::new();
    for draw in draws.read() {
        let happened = (**draw).clone();
        if let Some((_, count)) =
            individual_draws.iter_mut().find(|(first, _)| first.player == happened.player)
        {
            *count = count.saturating_add(1);
        } else {
            individual_draws.push((happened, 1));
        }
    }
    let state = state.into_inner();
    for (instruction, count) in individual_draws {
        let player = instruction.player;
        let turn_number = state.turn.number;
        let record = answers
            .entities
            .get(*player)
            .ok()
            .and_then(|entity| entity.get::<players::CardsDrawnThisTurn>().copied());
        let drawn_this_turn = record.map_or(0, |record| record.count_for(turn_number));
        let allowed = answers.value::<rules::DrawsPerTurn>(*player).remaining(drawn_this_turn);
        let effective_count = count.min(allowed);
        let Some(library) = zones.find(LIBRARY, Some(player)) else {
            continue;
        };
        let drawn_from_top: Vec<Entity> = zone_contents.get(library).map_or_default(|contents| {
            let requested = usize::try_from(effective_count).unwrap_or(usize::MAX);
            contents.iter().take(requested).copied().collect()
        });
        let drawn_count = u32::try_from(drawn_from_top.len()).unwrap_or(u32::MAX);
        if let Some(hand) = zones.find(HAND, Some(player)) {
            for card in &drawn_from_top {
                let Ok((definition, owner, has_token)) = cards.get(*card) else {
                    continue;
                };
                let drawn_card = zones::move_object(
                    &mut commands,
                    *card,
                    definition.clone(),
                    *owner,
                    has_token.then_some(cards::Token),
                    hand,
                );
                did_draws.write(Did(events::Draw {
                    drawn: vec![drawn_card],
                    ..instruction.clone()
                }));
            }
        }
        if let Some(mut record) = record {
            record.record_draw(turn_number, drawn_count);
            commands.entity(*player).insert(record);
        }
        if drawn_count < effective_count {
            attempted.write(Attempt(events::DrawFromEmptyLibrary { player }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD_ORDER;
    use crate::MAY;
    use crate::actions;
    use crate::events;
    use crate::history;
    use crate::mana;
    use crate::players;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND, LIBRARY};
    use vocabulary::logic::event::Event;

    #[test]
    fn divination_draws_two_until_spirit_of_the_labyrinth_caps_it_at_one() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION, DIVINATION, SPIRIT_OF_THE_LABYRINTH])
                .library([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER, FOREST])
                .mana_pool(mana![2, U, 1, W, 2, U]),
            P2,
        ]);
        let [divination_1, divination_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(DIVINATION)?;
        let [spirit] = game.player(p1).cards_in(HAND).exactly::<1>(SPIRIT_OF_THE_LABYRINTH)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;
        let [murder] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MURDER)?;
        let [forest] = game.player(p1).cards_in(LIBRARY).exactly::<1>(FOREST)?;

        game.play([p1.cast(divination_1).pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.moved(bolt).to(HAND).of(p1));
        assert!(game.moved(divination_1).to(GRAVEYARD).of(p1));
        let Some(history) = game
            .app
            .world()
            .iter_entities()
            .find_map(|entity| entity.get::<history::GameHistory>())
        else {
            panic!("the game has one history entity");
        };
        let draw_amounts: Vec<_> = history
            .happened_rows
            .iter()
            .filter(|row| row.event == *events::Draw::ID && row.arg == *events::Draw::AMOUNT)
            .collect();
        assert_eq!(draw_amounts.len(), 2);
        assert!(draw_amounts.iter().all(|row| row.value == frogmyr::Value::Int(1)));

        game.play([p1.cast(spirit).pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(spirit).to(BATTLEFIELD).of(p1));

        game.play([p1.cast(divination_2).pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(divination_2).to(GRAVEYARD).of(p1));
        assert!(game.card(murder).is_in(LIBRARY).of(p1));
        assert!(game.card(forest).is_in(LIBRARY).of(p1));
        Ok(())
    }

    #[test]
    fn sign_in_blood_draw_two_is_replaced_by_lose_two_with_painful_lessons() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGN_IN_BLOOD])
                .library([LIGHTNING_BOLT, MURDER])
                .battlefield([TEST_PAINFUL_LESSONS])
                .mana_pool(mana![B, B]),
            P2,
        ]);
        let [sign_in_blood] = game.player(p1).cards_in(HAND).exactly::<1>(SIGN_IN_BLOOD)?;
        game.play([
            p1.cast(sign_in_blood).targeting(p1).end_turn(),
            p2.end_turn(),
        ])?;
        game.tick();
        assert!(!game.player(p1).cards_in(HAND).has(LIGHTNING_BOLT));
        assert!(!game.player(p1).cards_in(HAND).has(MURDER));
        assert_eq!(game.life(p1), 16);
        Ok(())
    }

    #[test]
    fn draw_step_draw_one_is_not_replaced_with_painful_lessons() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([TEST_PAINFUL_LESSONS]).library([GRIZZLY_BEARS, LIGHTNING_BOLT]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let hand_before = game.player(p1).cards_in(HAND).count();

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 1);
        assert_eq!(game.life(p1), 20);
        Ok(())
    }

    #[test]
    fn dredge_replaces_the_draw_with_mill_and_return() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
            P2,
        ]);
        let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.choose_replacement(0)])?;
        game.tick();
        assert!(game.moved(imp).to(HAND).of(p1));
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 2);
        Ok(())
    }

    #[test]
    fn declining_dredge_draws_the_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.graveyard([STINKWEED_IMP]).library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                MURDER,
                FOREST,
                ISLAND,
                SWAMP,
                MOUNTAIN,
            ]),
            P2,
        ]);
        let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
        let [top] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.choose_replacement(1)])?;
        game.tick();
        assert!(game.moved(top).to(HAND).of(p1));
        assert!(game.card(imp).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 6);
        Ok(())
    }

    #[test]
    fn dredge_is_not_offered_with_fewer_cards_than_the_dredge_number() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 4]),
            P2,
        ]);
        let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        game.play([
            p1.pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before + 1);
        assert!(game.card(imp).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 3);
        Ok(())
    }

    #[test]
    fn two_dredge_cards_offer_a_choice_of_one_or_none() -> TestResult {
        let (mut game, [p1, _]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.graveyard([STINKWEED_IMP, STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
            P2,
        ]);
        game.play([p1.pass_priority()])?;
        let mut declined = 0;
        let mut idle_ticks = 0;
        while declined < 2 && idle_ticks < 100 {
            match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
                Some(actions::Choice::Replacement(choice)) => {
                    let index = choice
                        .options
                        .iter()
                        .position(|option| matches!(option, rules::ReplacementOutcome::Declined))
                        .expect("one option declines this dredge");
                    game.play([p1.choose_replacement(index)])?;
                    declined += 1;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                    game.act(p1, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    if game.priority().holder.is_some() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        assert_eq!(declined, 2, "both dredge offers were declined");
        game.tick();
        assert_eq!(game.player(p1).cards_in(GRAVEYARD).count(), 2);
        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 6);
        Ok(())
    }

    #[test]
    fn each_draw_of_divination_can_dredge_including_a_card_milled_by_the_first() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .graveyard([STINKWEED_IMP])
                .library([
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                    STINKWEED_IMP,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        let mut accepted = 0;
        let mut idle_ticks = 0;
        while accepted < 2 && idle_ticks < 100 {
            match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
                Some(actions::Choice::Replacement(_)) => {
                    game.play([p1.choose_replacement(0)])?;
                    accepted += 1;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                    game.act(p1, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    game.tick();
                }
            }
        }
        assert_eq!(accepted, 2, "both draws were dredged");
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        assert_eq!(
            game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 1);
        assert_eq!(game.player(p1).cards_in(GRAVEYARD).count(), 10);
        Ok(())
    }

    #[test]
    fn no_priority_between_the_two_draws_of_one_divination() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .graveyard([STINKWEED_IMP])
                .library([
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                    STINKWEED_IMP,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        let mut accepted = 0;
        let mut idle_ticks = 0;
        while accepted < 2 && idle_ticks < 100 {
            match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
                Some(actions::Choice::Replacement(_)) => {
                    game.play([p1.choose_replacement(0)])?;
                    accepted += 1;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                    game.act(p1, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                    if accepted == 1 {
                        assert_eq!(
                            game.priority().holder,
                            None,
                            "priority resumed between the draws of one instruction"
                        );
                        assert_eq!(game.stack().count(), 0, "a trigger went on the stack");
                    }
                }
                _ => {
                    idle_ticks += 1;
                    game.tick();
                }
            }
        }
        assert_eq!(accepted, 2, "both draws were dredged");
        Ok(())
    }

    #[test]
    fn second_dredge_survives_a_slow_graveyard_order_answer() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .graveyard([STINKWEED_IMP])
                .library([
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                    STINKWEED_IMP,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose_replacement(0)])?;
        for _ in 0..10 {
            game.tick();
        }
        let pending = game.app.world().resource::<actions::PendingChoice>().as_ref().cloned();
        let Some(actions::Choice::Pick(pick)) = pending else {
            panic!("the graveyard-order pick is still open after ten idle frames");
        };
        assert_eq!(pick.id, GRAVEYARD_ORDER);
        let cards: Vec<_> = pick.fixed().expect("fixed graveyard order").iter().copied().collect();
        game.act(p1, actions::Action::Choose(cards))?;
        game.play([p1.choose_replacement(0)])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        assert_eq!(
            game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        Ok(())
    }

    #[test]
    fn opponent_dredges_on_their_own_draw_step() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1,
            P2.active().graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
        ]);
        let [imp] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
        game.play([p2.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        game.play([p2.choose_replacement(0)])?;
        game.tick();
        assert!(game.moved(imp).to(HAND).of(p2));
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 2);
        Ok(())
    }

    #[test]
    fn each_player_draws_two_active_player_first() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.graveyard([STINKWEED_IMP]).library([
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    STINKWEED_IMP,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ]),
                P2.active()
                    .hand([VISION_SKEINS])
                    .graveyard([STINKWEED_IMP])
                    .library([
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        STINKWEED_IMP,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                        GRIZZLY_BEARS,
                    ])
                    .mana_pool(mana![1, U]),
            ]);
        let [skeins] = game.player(p2).cards_in(HAND).exactly::<1>(VISION_SKEINS)?;
        game.play([p2.cast(skeins).pass_priority(), p1.pass_priority()])?;
        let mut asked: Vec<players::PlayerId> = Vec::new();
        let mut accepted = 0;
        let mut idle_ticks = 0;
        while accepted < 4 && idle_ticks < 200 {
            match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
                Some(actions::Choice::Replacement(choice)) => {
                    asked.push(choice.player);
                    let handle = if choice.player == p1.id { p1 } else { p2 };
                    game.play([handle.choose_replacement(0)])?;
                    accepted += 1;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                    let owner = pick.player;
                    game.act(*owner, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    game.tick();
                }
            }
        }
        assert_eq!(accepted, 4, "every draw was dredged");
        assert_eq!(
            asked,
            [p2.id, p2.id, p1.id, p1.id],
            "121.2c active player first"
        );
        assert_eq!(
            game.player(p2).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        Ok(())
    }

    #[test]
    fn conceding_instead_of_answering_a_dredge_does_not_freeze_the_game() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.hand([DIVINATION])
                .graveyard([STINKWEED_IMP])
                .library([
                    GRIZZLY_BEARS,
                    LIGHTNING_BOLT,
                    MURDER,
                    FOREST,
                    STINKWEED_IMP,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![2, U]),
            P2.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P3,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([
            p1.cast(divination).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        let mut idle_ticks = 0;
        while !matches!(
            game.app.world().resource::<actions::PendingChoice>().as_ref(),
            Some(actions::Choice::Replacement(_))
        ) && idle_ticks < 100
        {
            game.tick();
            idle_ticks += 1;
        }
        assert!(
            matches!(
                game.app.world().resource::<actions::PendingChoice>().as_ref(),
                Some(actions::Choice::Replacement(_))
            ),
            "the dredge choice was never offered"
        );
        game.play([p1.concede()])?;
        idle_ticks = 0;
        while game.priority().holder.is_none() && idle_ticks < 100 {
            game.tick();
            idle_ticks += 1;
        }
        assert!(
            game.priority().holder.is_some(),
            "priority never resumed after the choosing player conceded"
        );
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        assert_ne!(game.priority().holder, Some(p1.id));
        let _ = p2;
        let _ = p3;
        Ok(())
    }

    #[test]
    fn conceding_instead_of_answering_vision_skeins_lets_the_next_players_draw() -> TestResult {
        let library = [
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            STINKWEED_IMP,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ];
        let (mut game, [p1, p2, p3]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.graveyard([STINKWEED_IMP]).library(library),
                P2.active()
                    .hand([VISION_SKEINS])
                    .graveyard([STINKWEED_IMP])
                    .library(library)
                    .mana_pool(mana![1, U]),
                P3.graveyard([STINKWEED_IMP]).library(library),
            ]);
        let [skeins] = game.player(p2).cards_in(HAND).exactly::<1>(VISION_SKEINS)?;
        game.play([
            p2.cast(skeins).pass_priority(),
            p3.pass_priority(),
            p1.pass_priority(),
        ])?;
        let mut waits = 0;
        while !matches!(
            game.app.world().resource::<actions::PendingChoice>().as_ref(),
            Some(actions::Choice::Replacement(_))
        ) && waits < 100
        {
            game.tick();
            waits += 1;
        }
        game.play([p2.concede()])?;
        let mut asked: Vec<players::PlayerId> = Vec::new();
        let mut accepted = 0;
        let mut idle_ticks = 0;
        while accepted < 4 && idle_ticks < 200 {
            match game.app.world().resource::<actions::PendingChoice>().as_ref().cloned() {
                Some(actions::Choice::Replacement(choice)) => {
                    asked.push(choice.player);
                    let handle = if choice.player == p1.id { p1 } else { p3 };
                    game.play([handle.choose_replacement(0)])?;
                    accepted += 1;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.id == GRAVEYARD_ORDER => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed graveyard order").iter().copied().collect();
                    let owner = pick.player;
                    game.act(*owner, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    game.tick();
                }
            }
        }
        assert_eq!(accepted, 4, "the players still in the game drew");
        assert_eq!(
            asked,
            [p3.id, p3.id, p1.id, p1.id],
            "121.2c order after P2 left"
        );
        assert_eq!(
            game.player(p3).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).exactly::<2>(STINKWEED_IMP)?.len(),
            2
        );
        Ok(())
    }

    #[test]
    fn drawing_two_cards_with_one_instruction_triggers_jaces_erasure_twice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .battlefield([JACES_ERASURE])
                .library([GRIZZLY_BEARS, LIGHTNING_BOLT, MURDER, FOREST])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 200 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
            match game.pending_choice() {
                Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                    game.play([p1.accept()])?;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(pick)) if pick.ordered => {
                    let cards: Vec<_> =
                        pick.fixed().expect("fixed trigger order").iter().copied().collect();
                    game.act(p1, actions::Action::Choose(cards))?;
                    idle_ticks = 0;
                }
                Some(actions::Choice::Pick(_)) if game.target_choice().is_some() => {
                    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
                    idle_ticks = 0;
                }
                _ => {
                    idle_ticks += 1;
                    if game.priority().holder.is_some() {
                        game.pass_priority()?;
                    } else {
                        game.tick();
                    }
                }
            }
        }
        game.tick();
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 10);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 2);
        Ok(())
    }

    #[test]
    fn an_opponents_draw_does_not_trigger_jaces_erasure() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([JACES_ERASURE]),
            P2.active().library([GRIZZLY_BEARS, LIGHTNING_BOLT]),
        ]);
        let [jace] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JACES_ERASURE)?;
        let _ = jace;
        game.play([p2.pass_priority(), p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.stack().count(), 0);
        assert!(game.pending_choice().is_none());
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 1);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        Ok(())
    }

    #[test]
    fn a_dredged_draw_does_not_trigger_jaces_erasure() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.battlefield([JACES_ERASURE]).graveyard([STINKWEED_IMP]).library([GRIZZLY_BEARS; 7]),
            P2,
        ]);
        let [imp] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(STINKWEED_IMP)?;
        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.choose_replacement(0)])?;
        game.tick();
        if let Some(actions::Choice::Pick(pick)) = game.pending_choice()
            && pick.id == GRAVEYARD_ORDER
        {
            let cards: Vec<_> =
                pick.fixed().expect("fixed graveyard order").iter().copied().collect();
            game.act(p1, actions::Action::Choose(cards))?;
        }
        game.tick();
        assert!(game.moved(imp).to(HAND).of(p1));
        assert_eq!(game.stack().count(), 0);
        assert!(game.pending_choice().is_none());
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 2);
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 12);
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 0);
        Ok(())
    }
}

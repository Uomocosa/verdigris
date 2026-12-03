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
/// A multi-card instruction is presented to replacements intact, so effects that refer to the
/// number of cards drawn (Test Painful Lessons) apply before the individual draws (121.2a); the
/// pipeline then writes one `Resolve<Draw>` per card. A replacement's own multi-card result is
/// split as it is announced, before any other replacement sees it (614.5, 616.1g). Each performed
/// draw writes one `Did<Draw>`.
///
/// A replacement that does not refer to the number still replaces a direct multi-card instruction
/// once: Thought Reflection on "draw two cards" yields two cards, not four. 121.2a reserves
/// instruction-first modification for effects "that refer to the number of cards drawn", and
/// 121.2 says "Cards may only be drawn one at a time"; offering the individual draws of a direct
/// instruction to further replacements needs a second announcement pass, not implemented yet.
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
        let happened = **draw;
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
                zones::move_object(
                    &mut commands,
                    *card,
                    definition.clone(),
                    *owner,
                    has_token.then_some(cards::Token),
                    hand,
                );
                did_draws.write(Did(instruction));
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
    use crate::events;
    use crate::history;
    use crate::mana;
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
}

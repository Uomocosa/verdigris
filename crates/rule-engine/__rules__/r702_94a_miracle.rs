use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ParamSet, Query, ResMut};
use vocabulary::keywords::r702_94a_miracle::MIRACLE_REVEALED;
use vocabulary::logic::Event;
use vocabulary::logic::event_args::EventArgs;
use vocabulary::terms;
use vocabulary::terms::KeywordId;

use crate::FIRST_CARD_DRAWN_THIS_TURN;
use crate::MAY;

use crate::Did;
use crate::actions;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 702.94a Miracle is a static ability linked to a triggered ability. (See rule 603.11.)
/// “Miracle [cost]” means “You may reveal this card from your hand as you draw it if it’s the
/// first card you’ve drawn this turn. When you reveal this card this way, you may cast it by
/// paying [cost] rather than its mana cost.”
///
/// # See also
///
/// 702.94b If a player chooses to reveal a card using its miracle ability, they play with that
/// card revealed until that card leaves their hand, that ability resolves, or that ability
/// otherwise leaves the stack. (See rule 701.20a.)
///
/// # Notes
///
/// 702.94b’s lasting revealed state is not modelled (no revealed state exists; transmute,
/// amplify and ripple record the same gap). The reveal choice is asked here, on the draw, and
/// accepting it marks the card `MIRACLE_REVEALED` and collects the linked trigger; declining
/// puts nothing on the stack.
pub fn r702_94a_miracle() -> ScheduleConfigs<ScheduleSystem> {
    (ask_about_the_drawn_card, take_the_reveal_answer).chain()
}

const MIRACLE_ID: KeywordId = KeywordId("702.94a/miracle");

fn is_a_miracle_card(answers: &rules::Rules, card: Entity) -> bool {
    answers.characteristics(card, true).triggered_abilities.iter().any(|ability| {
        ability.functions_in == Some(terms::ZoneName::Hand)
            && matches!(
                &ability.effect.kind,
                terms::EffectKind::CastForAlternativeCost(alternative)
                    if alternative.id == MIRACLE_ID
            )
    })
}

fn ask_about_the_drawn_card(
    mut draws: MessageReader<Did<events::Draw>>,
    mut asks: MessageWriter<actions::Ask>,
    answers: rules::Rules,
    designations: Query<&cards::Designations>,
    owners: Query<&cards::Owner>,
) {
    for draw in draws.read() {
        let drawn_cards = EventArgs::arg(&**draw, events::Draw::DRAWN)
            .and_then(|value| value.entities())
            .unwrap_or_default();
        for card in drawn_cards {
            let is_first =
                designations.get(card).is_ok_and(|held| held.contains(FIRST_CARD_DRAWN_THIS_TURN));
            if !is_first || !is_a_miracle_card(&answers, card) {
                continue;
            }
            let Ok(owner) = owners.get(card) else {
                continue;
            };
            bevy::log::debug!(
                target: "verdigris::702.94a",
                card = ?card,
                player = ?owner,
                "702.94a: this card was drawn first and has miracle; ask whether to reveal it"
            );
            asks.write(actions::Ask(actions::Choice::Pick(
                actions::PickChoice::from_may(**owner, card, Some(card)),
            )));
        }
    }
}

fn take_the_reveal_answer(
    mut answers_in: MessageReader<actions::Answered>,
    mut queue: ResMut<stack::TriggerQueue>,
    mut commands: Commands,
    mut rules_and_designations: ParamSet<(rules::Rules, Query<&mut cards::Designations>)>,
) {
    for answered in answers_in.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != MAY {
            continue;
        }
        let Some(card) = choice.source else {
            continue;
        };
        let accepted =
            matches!(&answered.answer, actions::Action::Choose(picked) if !picked.is_empty());
        if !accepted || !is_a_miracle_card(&rules_and_designations.p0(), card) {
            continue;
        }
        if let Ok(mut held) = rules_and_designations.p1().get_mut(card) {
            held.insert(MIRACLE_REVEALED);
        } else {
            let mut held = cards::Designations::default();
            held.insert(FIRST_CARD_DRAWN_THIS_TURN);
            held.insert(MIRACLE_REVEALED);
            commands.entity(card).insert(held);
        }
        bevy::log::debug!(
            target: "verdigris::702.94a",
            card = ?card,
            player = ?choice.player,
            "702.94a: revealed as drawn; the linked trigger (603.11) is collected"
        );
        let draw = events::Draw {
            player: choice.player,
            amount: 1,
            cause: events::Draw::ID,
            drawn: vec![card],
        };
        queue.push_provided_with_controller(
            &draw,
            [card],
            Some(choice.player),
            &rules_and_designations.p0(),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::MAY;
    use crate::actions;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, LIBRARY};

    #[test]
    fn the_first_card_drawn_for_the_turn_may_be_revealed_and_cast_for_its_miracle_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS, LIGHTNING_BOLT])
                .battlefield([ISLAND, ISLAND]),
            P2,
        ]);
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
            "702.94a: the reveal is offered as the card is drawn"
        );
        assert!(game.moved(mastery).to(HAND).of(p1));

        game.play([p1.accept()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100 && game.stack().count() == 0 {
            game.tick();
            idle_ticks += 1;
        }
        assert_eq!(
            game.stack().count(),
            1,
            "702.94a/603.11: the linked trigger goes on the stack once revealed"
        );
        let [trigger] = game.stack().exactly_trigger::<1>(TEMPORAL_MASTERY.trigger())?;
        let _ = trigger;

        let mut idle_ticks = 0;
        while idle_ticks < 100
            && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
        {
            if game.priority().holder.is_some() {
                game.pass_priority()?;
            } else {
                game.tick();
            }
            idle_ticks += 1;
        }
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
            "702.94a/608.2g: casting for the miracle cost is asked as the trigger resolves"
        );
        game.play([p1.accept()])?;
        game.play([
            p1.activate_ability(island_1.ability()),
            p1.activate_ability(island_2.ability()),
        ])?;

        assert!(
            game.stack().has(TEMPORAL_MASTERY),
            "702.94a: cast for the miracle cost {{1}}{{U}}"
        );
        assert!(game.is_tapped(island_1) && game.is_tapped(island_2));
        let mut idle_ticks = 0;
        while idle_ticks < 100 && game.mana_pool(p1) != mana![] {
            game.tick();
            idle_ticks += 1;
        }
        assert_eq!(game.mana_pool(p1), mana![], "the miracle cost was paid");
        Ok(())
    }

    #[test]
    #[ignore = "known bug: its spell exiles itself during resolution (\"Exile Temporal Mastery\"), but r608_2n buries it in the graveyard in the same settle, before the exile move is performed; expected: the card ends in exile (its Oracle text; 608.2n puts a resolving spell in the graveyard only as its final part); fix: perform a resolving spell's own zone-change moves before r608_2n, or have r608_2n skip a spell that already has a pending move off the stack"]
    fn a_miracle_cast_temporal_mastery_exiles_itself_as_it_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS, LIGHTNING_BOLT])
                .battlefield([ISLAND, ISLAND]),
            P2,
        ]);
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.accept()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100
            && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
        {
            if game.priority().holder.is_some() {
                game.pass_priority()?;
            } else {
                game.tick();
            }
            idle_ticks += 1;
        }
        game.play([p1.accept()])?;
        game.play([
            p1.activate_ability(island_1.ability()),
            p1.activate_ability(island_2.ability()),
        ])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100 && game.stack().count() > 0 {
            if game.priority().holder.is_some() {
                game.pass_priority()?;
            } else {
                game.tick();
                idle_ticks += 1;
            }
        }
        assert!(
            game.moved(mastery).to(EXILE).of(p1),
            "Temporal Mastery: “Exile Temporal Mastery” (its own text, not 608.2n)"
        );
        assert!(!game.moved(mastery).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn declining_the_reveal_puts_nothing_on_the_stack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS]).battlefield([ISLAND, ISLAND]),
            P2,
        ]);
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
            "702.94a: the reveal is offered"
        );
        game.play([p1.decline()])?;
        game.tick();

        assert_eq!(game.stack().count(), 0, "declined: no trigger on the stack");
        assert!(game.pending_choice().is_none());
        assert!(
            game.moved(mastery).to(HAND).of(p1),
            "the card stays in hand"
        );
        assert!(
            !game.is_tapped(island_1) && !game.is_tapped(island_2),
            "nothing was paid"
        );
        Ok(())
    }

    #[test]
    fn revealing_but_declining_the_cast_keeps_the_card_in_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1.library([TEMPORAL_MASTERY, GRIZZLY_BEARS]).battlefield([ISLAND, ISLAND]),
            P2,
        ]);
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;

        game.play([p1.pass_priority(), p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.accept()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100
            && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
        {
            if game.priority().holder.is_some() {
                game.pass_priority()?;
            } else {
                game.tick();
            }
            idle_ticks += 1;
        }
        game.play([p1.decline()])?;
        game.tick();

        assert_eq!(game.stack().count(), 0);
        assert!(
            game.moved(mastery).to(HAND).of(p1),
            "702.94a: not cast, still in hand"
        );
        assert!(
            !game.is_tapped(island_1) && !game.is_tapped(island_2),
            "nothing was paid"
        );
        Ok(())
    }

    #[test]
    fn the_second_card_of_a_two_card_draw_is_not_offered() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .library([GRIZZLY_BEARS, TEMPORAL_MASTERY, LIGHTNING_BOLT])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let _ = mastery;

        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100 && !game.moved(mastery).to(HAND).of(p1) {
            game.tick();
            idle_ticks += 1;
        }
        let mut idle_ticks = 0;
        while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
            if game.pending_choice().is_some() {
                game.tick();
                idle_ticks = 0;
                continue;
            }
            if game.priority().holder.is_some() {
                game.pass_priority()?;
                idle_ticks = 0;
            } else {
                game.tick();
                idle_ticks += 1;
            }
        }

        assert!(game.moved(mastery).to(HAND).of(p1), "both cards were drawn");
        assert_eq!(
            game.stack().count(),
            0,
            "702.94a: no offer for the second card"
        );
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn the_reveal_is_asked_before_the_second_card_of_one_instruction_is_drawn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION])
                .library([TEMPORAL_MASTERY, GRIZZLY_BEARS, LIGHTNING_BOLT])
                .mana_pool(mana![2, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [mastery] = game.player(p1).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(divination).pass_priority(), p2.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
            "702.94a: the reveal is asked mid-instruction"
        );
        assert!(
            game.moved(mastery).to(HAND).of(p1),
            "the first card was drawn"
        );
        assert!(
            game.card(bears).is_in(LIBRARY).of(p1),
            "121.2: the second card waits until the reveal is answered"
        );

        game.play([p1.accept()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100 && !game.moved(bears).to(HAND).of(p1) {
            game.tick();
            idle_ticks += 1;
        }
        assert!(
            game.moved(bears).to(HAND).of(p1),
            "then the second card is drawn"
        );
        let mut idle_ticks = 0;
        while idle_ticks < 100
            && !matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id)
        {
            if game.priority().holder.is_some() {
                game.pass_priority()?;
            } else {
                game.tick();
            }
            idle_ticks += 1;
        }
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p1.id),
            "702.94a/608.2g: the cast is asked when the trigger resolves"
        );
        game.play([p1.decline()])?;
        game.tick();
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }

    #[test]
    fn the_first_card_of_an_opponents_turn_draw_is_offered_to_that_player() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1,
            P2.active()
                .hand([DIVINATION])
                .library([TEMPORAL_MASTERY, GRIZZLY_BEARS])
                .mana_pool(mana![2, U]),
        ]);
        let [divination] = game.player(p2).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [mastery] = game.player(p2).cards_in(LIBRARY).exactly::<1>(TEMPORAL_MASTERY)?;
        let _ = mastery;

        game.play([p2.cast(divination).pass_priority(), p1.pass_priority()])?;
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Pick(pick)) if pick.id == MAY && pick.player == p2.id),
            "702.94a: first card drawn this turn, whoever’s turn it is"
        );
        game.play([p2.decline()])?;
        let mut idle_ticks = 0;
        while idle_ticks < 100 && (game.stack().count() > 0 || game.pending_choice().is_some()) {
            if game.pending_choice().is_some() {
                game.tick();
                idle_ticks = 0;
                continue;
            }
            if game.priority().holder.is_some() {
                game.pass_priority()?;
                idle_ticks = 0;
            } else {
                game.tick();
                idle_ticks += 1;
            }
        }
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }
}

use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::Did;
use crate::LIBRARY;
use crate::MAY;
use crate::Resolve;
use crate::STACK;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;
use vocabulary::terms;

/// 702.60a Ripple is a triggered ability that functions only while the card with ripple is on
/// the stack. “Ripple N” means “When you cast this spell, you may reveal the top N cards of
/// your library, or, if there are fewer than N cards in your library, you may reveal all the
/// cards in your library. If you reveal cards from your library this way, you may cast any of
/// those cards with the same name as this spell without paying their mana costs, then put all
/// revealed cards not cast this way on the bottom of your library in any order.”
///
/// # See also
///
/// 702.60b If a spell has multiple instances of ripple, each triggers separately.
///
/// # Notes
///
/// Revealed cards are not marked revealed (no revealed marker exists for a card staying in a
/// hidden zone, as in `r701_23a_r701_23b_r701_23e_search`): the top N cards are the revealed
/// set until they are cast or put on the bottom, and the rest stay clearly on the bottom in
/// the order they were revealed, which is an “any order” the CR allows. Casting a revealed
/// card goes through the ordinary casting stages (601.2c targets, 601.2f total cost, 601.2h
/// payment) with the alternative cost of 118.9: its own additional costs are offered
/// (601.2b), and cost increases and reductions apply to the free cast (118.9d, 601.2f).
///
/// A revealed card whose cast is then returned (732.1) stays in the library instead of
/// joining the rest on the bottom: “then put all revealed cards not cast this way on the
/// bottom of your library in any order” is only applied at proposal time today.
///
/// The rest are put on the bottom before the cast is finished, at proposal time, while
/// targets, additional costs and payment are still to come: that differs from “then put
/// all revealed cards not cast this way on the bottom of your library in any order”,
/// whose “then” follows the cast itself.
pub fn r702_60a_ripple() -> ScheduleConfigs<ScheduleSystem> {
    (
        reveal_the_top_cards,
        take_the_reveal_answer,
        take_the_cast_answer,
    )
        .chain()
}

const fn did(ripple: &stack::PendingFreeCast) -> Did<events::Ripple> {
    Did(events::Ripple {
        player: ripple.player,
        cause: ripple.cause,
        source: ripple.source,
        amount: ripple.amount,
    })
}

fn reveal_the_top_cards(
    mut ripples: MessageReader<Resolve<events::Ripple>>,
    mut asks: MessageWriter<actions::Ask>,
    mut did_ripples: MessageWriter<Did<events::Ripple>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
) {
    for ripple in ripples.read() {
        let ripple = (**ripple).clone();
        let Some(library) = lookup.find(LIBRARY, Some(ripple.player)) else {
            continue;
        };
        let revealed: Vec<Entity> = contents.get(library).map_or_default(|cards| {
            cards
                .iter()
                .take(usize::try_from(ripple.amount).unwrap_or(usize::MAX))
                .copied()
                .collect()
        });
        bevy::log::debug!(
            target: "verdigris::702.60a",
            player = ?ripple.player,
            source = ?ripple.source,
            amount = ripple.amount,
            revealed = revealed.len(),
            "702.60a: may reveal the top cards of the library"
        );
        if revealed.is_empty() {
            did_ripples.write(Did(ripple));
            continue;
        }
        if let Some(top) = revealed.first().copied() {
            asks.write(actions::Ask(actions::Choice::Pick(
                actions::PickChoice::from_may(ripple.player, top, Some(ripple.source)),
            )));
        }
        pending_casts.push(stack::PendingFreeCast {
            player: ripple.player,
            cause: ripple.cause,
            source: ripple.source,
            cards: revealed,
            found: None,
            ripple: true,
            amount: ripple.amount,
            cost: None,
        });
    }
}

fn card_parts(
    answers: &datalog::Answers,
    card: Entity,
) -> Option<(cards::CardDefinition, cards::Owner, bool)> {
    let definition = answers.rules.definitions.get(card).ok()?.clone();
    let entity = answers.rules.entities.get(card).ok()?;
    let owner = *entity.get::<cards::Owner>()?;
    let has_token = entity.get::<cards::Token>().is_some();
    Some((definition, owner, has_token))
}

fn take_the_reveal_answer(
    mut answers: MessageReader<actions::Answered>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut asks: MessageWriter<actions::Ask>,
    mut did_ripples: MessageWriter<Did<events::Ripple>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    datalog_answers: datalog::Answers,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != MAY {
            continue;
        }
        let Some(position) = pending_casts.iter().position(|pending| {
            pending.ripple
                && Some(pending.source) == choice.source
                && pending.player == choice.player
        }) else {
            continue;
        };
        let accepted =
            matches!(&answered.answer, actions::Action::Choose(picked) if !picked.is_empty());
        if !accepted {
            let pending = pending_casts.remove(position);
            did_ripples.write(did(&pending));
            continue;
        }
        let Some(pending_ref) = pending_casts.get(position) else {
            continue;
        };
        let spell_name = datalog_answers
            .rules
            .definitions
            .get(pending_ref.source)
            .map_or_default(|definition| definition.name.as_str().to_owned());
        let castable: Vec<Entity> = pending_ref
            .cards
            .iter()
            .copied()
            .filter(|card| {
                datalog_answers
                    .rules
                    .definitions
                    .get(*card)
                    .is_ok_and(|definition| definition.name.as_str() == spell_name)
            })
            .collect();
        if castable.is_empty() {
            let pending = pending_casts.remove(position);
            let Some(library) = datalog_answers.rules.zones.find(LIBRARY, Some(pending.player))
            else {
                continue;
            };
            let rest: Vec<(Entity, Entity)> =
                pending.cards.iter().map(|card| (*card, library)).collect();
            pending.put_on_bottom_of_library(&mut moves, &rest, library, events::Ripple::ID);
            did_ripples.write(did(&pending));
            continue;
        }
        let Some(pending) = pending_casts.get(position) else {
            continue;
        };
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::RIPPLE_CAST,
            player: pending.player,
            source: Some(pending.source),
            among: actions::Candidates::Fixed(BTreeSet::from_iter(castable.iter().copied())),
            count: actions::Count::up_to(u32::try_from(castable.len()).unwrap_or(u32::MAX)),
            ordered: false,
        })));
    }
}

fn take_the_cast_answer(
    mut answers: MessageReader<actions::Answered>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut asks: MessageWriter<actions::Ask>,
    mut failures: ResMut<datalog::TranslationFailures>,
    mut did_ripples: MessageWriter<Did<events::Ripple>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    datalog_answers: datalog::Answers,
    mut commands: bevy::prelude::Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::RIPPLE_CAST {
            continue;
        }
        let Some(position) = pending_casts.iter().position(|pending| {
            pending.ripple
                && Some(pending.source) == choice.source
                && pending.player == choice.player
        }) else {
            continue;
        };
        let pending = pending_casts.remove(position);
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let chosen: Vec<Entity> = chosen.clone();
        let zones = &datalog_answers.rules.zones;
        let (Some(library), Some(stack_zone)) = (
            zones.find(LIBRARY, Some(pending.player)),
            zones.find(STACK, None),
        ) else {
            continue;
        };
        let mut cast: Vec<Entity> = Vec::new();
        for card in &chosen {
            if let Some((definition, owner, has_token)) = card_parts(&datalog_answers, *card)
                && pending.cast_during_resolution(
                    &mut commands,
                    &mut asks,
                    &mut failures,
                    &datalog_answers,
                    &stack::FreeCast {
                        card: *card,
                        definition,
                        owner,
                        has_token,
                        stack_zone,
                        from_zone: library,
                        from: terms::ZoneName::Library,
                        alternative: terms::AlternativeCost::mana_only(
                            terms::KeywordId("702.60a/ripple"),
                            cards::Cost::default(),
                            terms::ZoneName::Library,
                        ),
                        outcome: None,
                    },
                )
            {
                cast.push(*card);
            }
        }
        let rest: Vec<(Entity, Entity)> = pending
            .cards
            .iter()
            .filter(|card| !cast.contains(card))
            .map(|card| (*card, library))
            .collect();
        pending.put_on_bottom_of_library(&mut moves, &rest, library, events::Ripple::ID);
        did_ripples.write(did(&pending));
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::cards;
    use bevy::prelude::Entity;

    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    #[test]
    fn ripple_casts_a_revealed_card_with_the_same_name_without_paying_and_puts_the_rest_on_the_bottom()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SURGING_FLAME]).mana_pool(mana![1, R]).library([
                SURGING_FLAME,
                MOUNTAIN,
                SURGING_FLAME,
                FOREST,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [flame] = game.player(p1).cards_in(HAND).exactly::<1>(SURGING_FLAME)?;
        let [top_flame, _second_flame] =
            game.player(p1).cards_in(LIBRARY).exactly::<2>(SURGING_FLAME)?;

        game.play([
            p1.cast(flame).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![top_flame.into()]))?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        game.tick();
        assert_eq!(
            game.stack().count(),
            3,
            "original, rippled Surging Flame and its own ripple trigger on the stack"
        );
        assert!(
            game.pending_choice().is_none(),
            "the rippled spell's target was answered"
        );

        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let names: Vec<String> = remaining
            .iter()
            .map(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .map_or_default(|definition| definition.name.as_str().to_owned())
            })
            .collect();
        assert_eq!(
            names,
            vec!["Grizzly Bears", "Mountain", "Surging Flame", "Forest"]
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.life(p2), 18);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.life(p2), 16);
        assert!(game.moved(top_flame).to(GRAVEYARD).of(p1));
        assert!(game.moved(flame).to(GRAVEYARD).of(p1));
        Ok(())
    }
}

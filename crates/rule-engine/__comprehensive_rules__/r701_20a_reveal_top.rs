use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};
use std::collections::BTreeSet;

use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::terms;

/// 701.20a To reveal a card, show that card to all players for a brief time. If an effect
/// causes a card to be revealed, it remains revealed for as long as necessary to complete the
/// parts of the effect that card is relevant to. If the cost to cast a spell or activate an
/// ability includes revealing a card, or if a card is revealed because an ability is activated
/// from a hidden zone (see rule 602.2a), the card remains revealed from the time the spell or
/// ability is announced until the time it leaves the stack. If revealing a card causes a
/// triggered ability to trigger, the card remains revealed until that triggered ability
/// leaves the stack. If that ability isn’t put onto the stack the next time a player would
/// receive priority, the card ceases to be revealed.
///
/// # Notes
///
/// Revealing named cards (`events::Reveal`: a search's found cards, 702.29e, 702.53a) writes
/// the corresponding `Did<Reveal>` here and keeps no marker either: the card is shown and
/// then moves on as its effect says.
///
/// Revealing from the top of a library (400.1, 401.5) shows the top N cards; the cards stay
/// in the library (701.20b: “Revealing a card doesn't cause it to leave the zone it's in”)
/// and no revealed marker is kept (as in `r701_23a_r701_23b_r701_23e_search`): the revealed
/// set is the pending record below until the follow-up is applied. The follow-up's pick is
/// asked here, among the revealed cards matching the reveal's filter (702.60a: “with the
/// same name as this spell”), up to all of them; the follow-up is then applied with the
/// picked cards as its created objects (`ArgRef::Created`), so a cast instruction in
/// it casts exactly those. What follows a cast in the follow-up waits for every cast the
/// pick announced: it is held in the same hold the untargeted choice and search use
/// (`ResolutionMayState::answer_choose`, 608.2c) and applied when each
/// `Did<CastDuringResolution>` has reported the cast's end (601.2i, or 732.1's returned
/// cast), with the revealed cards still in the library then as the ones that weren't cast
/// (`ArgRef::Created`, 702.60a: “then put all revealed cards not cast this way on
/// the bottom of your library in any order”). A reveal of an empty library applies nothing
/// and releases the hold at once. The “you may reveal” (702.60a) is the may that announced
/// this reveal, applied before the reveal happens. The rest after the casts is kept in
/// the pending record and applied by `r608_2g_put_rest_after_cast` when the casts
/// finish; the instructions held after the reveal itself (`ResolutionMayState::choose_rest`,
/// 608.2c: “The controller of the spell or ability follows its instructions in the order
/// written”) are not overwritten here, so they resume after that rest.
///
/// A cast from the library (ripple, 702.60a) gets no verdict from the solver, which
/// does not project a library card as a cast candidate, so `prohibited_reasons`
/// returns no reasons for it and such a cast is not checked against “can't cast”
/// effects (601.3: “A player can begin to cast a spell only if a rule or effect
/// allows that player to cast it and no rule or effect prohibits that player from
/// casting it”; 702.50b epic: “A player can’t cast spells once a spell with epic
/// they control resolves”). Epic itself cannot get there in ordinary play: it is
/// on sorceries, so it cannot resolve while a ripple trigger waits. Ordinary
/// cards reach the same gap: Rule of Law (“Each player can’t cast more than one
/// spell each turn”) prohibits the rippled cast when the spell that rippled was
/// already that turn’s one spell, so the revealed card must not be cast and goes
/// on the bottom of the library instead (702.60a), which
/// `a_rippled_cast_rule_of_law_prohibits_stays_in_the_library` records.
pub fn r701_20a_reveal_top() -> ScheduleConfigs<ScheduleSystem> {
    (
        reveal_the_cards,
        take_the_pick_answer,
        reveal_the_named_cards,
    )
        .chain()
}

fn reveal_the_named_cards(
    mut reveals: MessageReader<Resolve<events::Reveal>>,
    mut did_reveals: MessageWriter<Did<events::Reveal>>,
) {
    for reveal in reveals.read() {
        let reveal = (**reveal).clone();
        bevy::log::debug!(
            target: "verdigris::701.20a",
            player = ?reveal.player,
            source = ?reveal.source,
            cards = reveal.cards.len(),
            "701.20a: revealing the named cards"
        );
        did_reveals.write(Did(reveal));
    }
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

fn apply_follow_up(
    entry: &stack::PendingTopCard,
    chosen: Vec<Entity>,
    may: &mut stack::ResolutionMayState,
    resolutions: &mut MessageWriter<stack::Resolution>,
    pending: &mut stack::PendingTopCards,
    commands: &mut Commands,
    lookup: &zones::ZoneLookup,
    in_zones: &Query<&zones::InZone>,
    left: &zones::LeftZoneLookup,
    answers: &rules::Rules,
) {
    let Some(then) = entry.then.clone() else {
        release(may, resolutions, entry.spell);
        return;
    };
    let (first, rest) = then.split_first();
    let cast = rules::FollowUp::new(entry.source, entry.player, entry.cause, chosen);
    let event = events::AbilityContext {
        spell_or_ability: entry.source,
    };
    let mut context = cast.context(&event, answers);
    context.agreed = true;
    let casts = cast.perform_counting_casts_with_context(&first, &context, commands);
    bevy::log::debug!(
        target: "verdigris::701.20a",
        source = ?entry.source,
        spell = ?entry.spell,
        casts,
        held_rest = rest.is_some(),
        "701.20a: applying the follow-up once the pick is answered"
    );
    match (casts, &rest) {
        (0, Some(rest)) => {
            let remaining = entry.not_cast(lookup, in_zones, left);
            let _ = rules::FollowUp::new(entry.source, entry.player, entry.cause, remaining)
                .perform_counting_casts(rest, answers, commands);
            release(may, resolutions, entry.spell);
        }
        (0, None) => release(may, resolutions, entry.spell),
        (outstanding, rest) => {
            may.choose_pending = Some(entry.spell);
            may.pending = Some(entry.spell);
            may.choose_outstanding = outstanding;
            pending.push(stack::PendingTopCard {
                then: None,
                rest: rest.clone(),
                outstanding,
                ..entry.clone()
            });
        }
    }
}

fn reveal_the_cards(
    mut reveals: MessageReader<Resolve<events::RevealTop>>,
    mut asks: MessageWriter<actions::Ask>,
    mut answered: MessageWriter<actions::Answered>,
    mut did_reveals: MessageWriter<Did<events::RevealTop>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingTopCards>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for reveal in reveals.read() {
        let reveal = (**reveal).clone();
        let revealed: Vec<Entity> = lookup
            .find(terms::ZoneName::from(reveal.zone), Some(reveal.player))
            .and_then(|library| contents.get(library).ok())
            .map_or_default(|cards| {
                cards
                    .iter()
                    .copied()
                    .take(usize::try_from(reveal.count).unwrap_or(usize::MAX))
                    .collect()
            });
        bevy::log::debug!(
            target: "verdigris::701.20a",
            player = ?reveal.player,
            source = ?reveal.source,
            count = reveal.count,
            revealed = revealed.len(),
            "701.20a: revealing the top cards of the library"
        );
        did_reveals.write(Did(events::RevealTop {
            revealed: revealed.clone(),
            ..reveal.clone()
        }));
        if revealed.is_empty() || reveal.then.is_none() {
            release(may, &mut resolutions, reveal.spell);
            continue;
        }
        let entry = stack::PendingTopCard {
            spell: reveal.spell,
            source: reveal.source,
            player: reveal.player,
            cause: reveal.cause,
            kind: stack::PendingTopKind::Reveal,
            zone: reveal.zone,
            cards: revealed.clone(),
            then: reveal.then.as_deref().cloned(),
            rest: None,
            outstanding: 0,
            found: None,
        };
        let context = events::AbilityContext {
            spell_or_ability: reveal.source,
        };
        let castable: Vec<Entity> = revealed
            .iter()
            .copied()
            .filter(|card| {
                reveal
                    .filter
                    .as_ref()
                    .is_none_or(|filter| answers.eval(filter, &context, Some(*card)))
            })
            .collect();
        let choice = actions::PickChoice {
            id: events::REVEAL_CAST,
            player: reveal.player,
            source: Some(reveal.source),
            among: actions::Candidates::Fixed(BTreeSet::from_iter(castable.iter().copied())),
            count: actions::Count::up_to(u32::try_from(castable.len()).unwrap_or(u32::MAX)),
            ordered: false,
        };
        pending.push(entry);
        if castable.is_empty() {
            answered.write(actions::Answered {
                choice: actions::Choice::Pick(choice),
                answer: actions::Action::Choose(Vec::new()),
            });
        } else {
            asks.write(actions::Ask(actions::Choice::Pick(choice)));
        }
    }
}

fn take_the_pick_answer(
    mut answers_read: MessageReader<actions::Answered>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingTopCards>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left: zones::LeftZoneLookup,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for answered in answers_read.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::REVEAL_CAST {
            continue;
        }
        let Some(position) = pending.iter().position(|entry| {
            entry.kind == stack::PendingTopKind::Reveal
                && entry.rest.is_none()
                && Some(entry.source) == choice.source
                && entry.player == choice.player
        }) else {
            continue;
        };
        let entry = pending.remove(position);
        let chosen: Vec<Entity> = match &answered.answer {
            actions::Action::Choose(found) => found.clone(),
            _ => Vec::new(),
        };
        apply_follow_up(
            &entry,
            chosen,
            may,
            &mut resolutions,
            &mut pending,
            &mut commands,
            &lookup,
            &in_zones,
            &left,
            &answers,
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::cards;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    const REVEAL_THEN_GAIN: Card = Card {
        name: TestCardName("Reveal Then Gain"),
        definition: || {
            use vocabulary::prelude::*;
            cards::sorcery("Reveal Then Gain", cost![W]).spell(
                reveal_top(2, LIBRARY.of(YOU))
                    .matching(card_type(CREATURE))
                    .then(|revealed| {
                        cast_without_paying(revealed.chosen())
                            & put(revealed.not_cast()).on_bottom_of(LIBRARY.of(YOU))
                    })
                    .then(|_| gain_life(3)),
            )
        },
    };

    const REVEAL_CAST_AND_GAIN: Card = Card {
        name: TestCardName("Reveal Cast And Gain"),
        definition: || {
            use vocabulary::prelude::*;
            cards::sorcery("Reveal Cast And Gain", cost![W]).spell(
                reveal_top(2, LIBRARY.of(YOU)).matching(card_type(CREATURE)).then(|revealed| {
                    cast_without_paying(revealed.chosen())
                        & put(revealed.not_cast()).on_bottom_of(LIBRARY.of(YOU))
                }) & gain_life(3),
            )
        },
    };

    #[test]
    fn a_second_follow_up_after_a_reveal_still_applies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REVEAL_THEN_GAIN]).mana_pool(mana![W]).library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                FOREST,
            ]),
            P2,
        ]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(REVEAL_THEN_GAIN)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(spell).pass_priority(), p2.pass_priority()])?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "701.20a: the revealed cards that could be cast are asked about"
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        for _ in 0..40 {
            game.tick();
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..12 {
            game.tick();
        }
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS),
            "701.20a: the revealed Grizzly Bears was cast"
        );
        assert_eq!(
            game.life(p1),
            23,
            "608.2c: the second follow-up after the reveal, gain 3 life, still applies"
        );
        Ok(())
    }

    #[test]
    fn gain_after_a_cast_revealed_card_still_applies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REVEAL_CAST_AND_GAIN]).mana_pool(mana![W]).library([
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
                FOREST,
            ]),
            P2,
        ]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(REVEAL_CAST_AND_GAIN)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(spell).pass_priority(), p2.pass_priority()])?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "701.20a: the revealed cards that could be cast are asked about"
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        for _ in 0..40 {
            game.tick();
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..12 {
            game.tick();
        }
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS),
            "701.20a: the revealed Grizzly Bears was cast"
        );
        assert_eq!(
            game.life(p1),
            23,
            "608.2c: the instruction after the reveal, gain 3 life, still applies"
        );
        Ok(())
    }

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
        for _ in 0..40 {
            if game.target_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.target_choice().is_some(),
            "601.2c: the rippled spell's target is asked while the cast is being paid for"
        );
        {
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
                vec!["Mountain", "Surging Flame", "Forest", "Grizzly Bears"],
                "702.60a: 'then put…' follows the casts, so the rest is not on the bottom while the cast is still being paid for"
            );
        }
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

    #[test]
    #[ignore = "known bug: a rippled cast gets no verdict from the solver (a library card is not projected as a cast candidate), so Rule of Law does not prohibit it and the revealed Surging Flame is cast anyway; expected: 601.3 prohibits beginning the second cast that turn, so nothing casts it and it goes on the bottom of the library (702.60a); fix: give a cast during resolution a legality verdict for a library card, in prohibited_reasons (mtds/pending_free_cast/prohibited_reasons.rs)"]
    fn a_rippled_cast_rule_of_law_prohibits_stays_in_the_library() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RULE_OF_LAW]).hand([SURGING_FLAME]).mana_pool(mana![1, R]).library([
                SURGING_FLAME,
                MOUNTAIN,
                FOREST,
                GRIZZLY_BEARS,
                LIGHTNING_BOLT,
            ]),
            P2,
        ]);
        let [flame] = game.player(p1).cards_in(HAND).exactly::<1>(SURGING_FLAME)?;
        let [top_flame] = game.player(p1).cards_in(LIBRARY).exactly::<1>(SURGING_FLAME)?;

        game.play([
            p1.cast(flame).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![top_flame.into()]))?;
        for _ in 0..40 {
            if game.target_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.target_choice().is_none(),
            "601.3: Rule of Law prohibits beginning to cast a second spell this turn, so the rippled Surging Flame is not cast and no target is asked for it"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(
            game.life(p2),
            18,
            "702.60a: only the first Surging Flame was cast, so it alone deals 2 damage"
        );
        assert!(
            game.player(p1).cards_in(LIBRARY).has(SURGING_FLAME),
            "702.60a: the revealed card that was not cast goes on the bottom of the library"
        );
        assert!(
            !game.moved(top_flame).to(GRAVEYARD).of(p1),
            "601.3: the prohibited rippled cast never begins, so the revealed Surging Flame never reaches the stack or the graveyard"
        );
        Ok(())
    }
}

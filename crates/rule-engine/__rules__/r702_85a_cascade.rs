use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::LIBRARY;
use crate::MAY;
use crate::Resolve;
use crate::STACK;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::logic::event::Event;
use vocabulary::terms;

/// 702.85a Cascade is a triggered ability that functions only while the spell with cascade is
/// on the stack. “Cascade” means “When you cast this spell, exile cards from the top of your
/// library until you exile a nonland card whose mana value is less than this spell’s mana
/// value. You may cast that card without paying its mana cost if the resulting spell’s mana
/// value is less than this spell’s mana value. Then put all cards exiled this way that weren’t
/// cast on the bottom of your library in a random order.”
///
/// # See also
///
/// 702.85b If an effect allows a player to take an action with one or more of the exiled
/// cards “as you cascade,” the player may take that action after they have finished exiling
/// cards due to the cascade ability. This action is taken before choosing whether to cast the
/// last exiled card or, if no appropriate card was exiled, before putting the exiled cards on
/// the bottom of their library in a random order.
///
/// 702.85c If a spell has multiple instances of cascade, each triggers separately.
///
/// # Notes
///
/// The spell’s mana value is read through `characteristics`, which adds the chosen X while the
/// spell is on the stack (202.3e) and counts X as 0 otherwise. So a spell that left the stack
/// compares its printed value instead of its last known value: a known bug, recorded as the
/// ignored test `cascade_after_its_x_spell_was_countered` (608.2h). The found card’s mana value is
/// printed: it is off the stack when it is compared. An {X} card cascaded in is cast without paying
/// its mana cost, and 107.3b says “the only legal choice for X is 0” then: with untapped mana the
/// cast gets X 0 without a question (`r601_2c_targets` test
/// `cascaded_x_spell_with_untapped_mana_gets_x_zero_without_asking`). 702.85b’s “as you cascade”
/// actions have no card yet: no effect offers one, so there is no action to take before the cast
/// choice. Casting the found card goes through the ordinary casting stages (601.2c targets, 601.2f
/// total cost, 601.2h payment) with the alternative cost of 118.9: its own additional costs are
/// offered (601.2b), and cost increases and reductions apply to the free cast (118.9d, 601.2f).
///
/// A cascaded card whose cast is then returned (732.1: the increased cost cannot be paid)
/// stays in exile instead of joining the rest on the bottom: “put all cards exiled this way
/// that weren’t cast on the bottom of your library in a random order” is only applied at
/// proposal time today, and a returned cast is not re-bottomed.
///
/// The rest are put on the bottom before the cast is finished, at proposal time, while
/// targets, additional costs and payment are still to come: that differs from “Then put
/// all cards exiled this way that weren’t cast on the bottom of your library in a random
/// order”, whose “Then” follows the cast itself.
pub fn r702_85a_cascade() -> ScheduleConfigs<ScheduleSystem> {
    (
        exile_until_found,
        take_the_cast_answer,
        finish_without_a_found_card,
    )
        .chain()
}

type CascadedCard<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Owner,
        Has<cards::Token>,
    ),
>;

fn current(left_zone: &Query<&zones::LeftZone>, mut card: Entity) -> Entity {
    while let Ok(next) = left_zone.get(card) {
        card = **next;
    }
    card
}

fn shuffled(cards: &mut [Entity], rng: &mut rules::GameRng) {
    for i in (1..cards.len()).rev() {
        let j = rng.next_below(i.saturating_add(1));
        cards.swap(i, j);
    }
}

fn bottom_the_rest(
    moves: &mut MessageWriter<Attempt<events::MoveToZone>>,
    in_zones: &Query<&zones::InZone>,
    left_zone: &Query<&zones::LeftZone>,
    pending: &stack::PendingFreeCast,
    except: Option<Entity>,
    library: Entity,
    rng: &mut rules::GameRng,
) {
    let mut rest: Vec<Entity> = pending
        .cards
        .iter()
        .map(|card| current(left_zone, *card))
        .filter(|card| Some(*card) != except)
        .collect();
    shuffled(&mut rest, rng);
    let rest: Vec<(Entity, Entity)> = rest
        .into_iter()
        .filter_map(|card| in_zones.get(card).ok().map(|from| (card, **from)))
        .collect();
    pending.put_on_bottom_of_library(moves, &rest, library, events::Cascade::ID);
}

fn exile_until_found(
    mut cascades: MessageReader<Resolve<events::Cascade>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut asks: MessageWriter<actions::Ask>,
    mut did_cascades: MessageWriter<Did<events::Cascade>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
    cards: CascadedCard<'_, '_>,
    answers: rules::Rules,
) {
    for cascade in cascades.read() {
        let cascade = (**cascade).clone();
        let (Some(library), Some(exile)) = (
            lookup.find(LIBRARY, Some(cascade.player)),
            lookup.find(EXILE, None),
        ) else {
            continue;
        };
        let spell_mana_value = answers.characteristics(cascade.source, false).mana_value;
        let mut exiled: Vec<Entity> = Vec::new();
        let mut found: Option<Entity> = None;
        if let Ok(library_cards) = contents.get(library) {
            for card in library_cards.iter().copied() {
                let Ok((definition, ..)) = cards.get(card) else {
                    continue;
                };
                exiled.push(card);
                let stops = !definition.type_line.types.contains(&terms::CardType::Land)
                    && definition.cost.mana_value() < spell_mana_value;
                if stops {
                    found = Some(card);
                    break;
                }
            }
        }
        bevy::log::debug!(
            target: "verdigris::702.85a",
            player = ?cascade.player,
            source = ?cascade.source,
            spell_mana_value,
            exiled = exiled.len(),
            found = ?found,
            "702.85a: exiling from the top of the library until a nonland card with a smaller mana value"
        );
        for card in &exiled {
            moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: *card,
                to: exile,
                from: Some(library),
                cause: events::Cascade::ID,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            }));
        }
        if exiled.is_empty() {
            did_cascades.write(Did(cascade));
            continue;
        }
        if let Some(found_card) = found {
            asks.write(actions::Ask(actions::Choice::Pick(
                actions::PickChoice::from_may(cascade.player, found_card, Some(cascade.source)),
            )));
        }
        pending_casts.push(stack::PendingFreeCast {
            player: cascade.player,
            cause: cascade.cause,
            source: cascade.source,
            cards: exiled,
            found,
            ripple: false,
            amount: 0,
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

fn take_the_cast_answer(
    mut answers: MessageReader<actions::Answered>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut asks: MessageWriter<actions::Ask>,
    mut failures: ResMut<datalog::TranslationFailures>,
    mut did_cascades: MessageWriter<Did<events::Cascade>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    mut rng: ResMut<rules::GameRng>,
    datalog_answers: datalog::Answers,
    left_zone: Query<&zones::LeftZone>,
    mut commands: bevy::prelude::Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != MAY {
            continue;
        }
        let Some(position) = pending_casts.iter().position(|pending| {
            !pending.ripple
                && Some(pending.source) == choice.source
                && pending.found != choice.source
                && pending.player == choice.player
        }) else {
            continue;
        };
        let pending = pending_casts.remove(position);
        let accepted =
            matches!(&answered.answer, actions::Action::Choose(picked) if !picked.is_empty());
        let zones = &datalog_answers.rules.zones;
        let (Some(library), Some(stack_zone)) = (
            zones.find(LIBRARY, Some(pending.player)),
            zones.find(STACK, None),
        ) else {
            continue;
        };
        let mut cast_current: Option<Entity> = None;
        if accepted && let Some(found) = pending.found {
            let found_current = current(&left_zone, found);
            if let Some((definition, owner, has_token)) =
                card_parts(&datalog_answers, found_current)
            {
                let exile = zones.find(EXILE, None).unwrap_or(stack_zone);
                let cast = pending.cast_during_resolution(
                    &mut commands,
                    &mut asks,
                    &mut failures,
                    &datalog_answers,
                    &stack::FreeCast {
                        card: found_current,
                        definition,
                        owner,
                        has_token,
                        stack_zone,
                        from_zone: exile,
                        from: terms::ZoneName::Exile,
                        alternative: terms::AlternativeCost::mana_only(
                            terms::KeywordId("702.85a/cascade"),
                            cards::Cost::default(),
                            terms::ZoneName::Exile,
                        ),
                        outcome: None,
                    },
                );
                if cast {
                    cast_current = Some(found_current);
                }
            }
        }
        bottom_the_rest(
            &mut moves,
            &datalog_answers.rules.in_zone,
            &left_zone,
            &pending,
            cast_current,
            library,
            &mut rng,
        );
        did_cascades.write(Did(events::Cascade {
            player: pending.player,
            cause: pending.cause,
            source: pending.source,
        }));
    }
}

fn finish_without_a_found_card(
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_cascades: MessageWriter<Did<events::Cascade>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    mut rng: ResMut<rules::GameRng>,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
) {
    while let Some(position) = pending_casts.iter().position(|pending| {
        !pending.ripple
            && pending.found.is_none()
            && pending.cards.iter().all(|card| {
                let current_card = current(&left_zone, *card);
                in_zones.get(current_card).is_ok_and(|zone| lookup.contains(EXILE, **zone))
            })
    }) {
        let pending = pending_casts.remove(position);
        let Some(library) = lookup.find(LIBRARY, Some(pending.player)) else {
            continue;
        };
        bottom_the_rest(
            &mut moves, &in_zones, &left_zone, &pending, None, library, &mut rng,
        );
        did_cascades.write(Did(events::Cascade {
            player: pending.player,
            cause: pending.cause,
            source: pending.source,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    #[test]
    fn cascade_casts_the_found_spell_without_paying_and_puts_the_rest_on_the_bottom() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF]).mana_pool(mana![2, R, G]).library([
                MOUNTAIN,
                FOREST,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        assert!(game.stack().has(LIGHTNING_BOLT));
        assert!(game.stack().has(BLOODBRAID_ELF));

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
        assert_eq!(names.first().map(String::as_str), Some("Grizzly Bears"));
        assert_eq!(names.len(), 3);
        assert!(names.contains(&"Mountain".to_string()));
        assert!(names.contains(&"Forest".to_string()));
        assert!(!names.contains(&"Lightning Bolt".to_string()));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17);
        assert!(game.moved(bolt).to(crate::GRAVEYARD).of(p1));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(BLOODBRAID_ELF));
        Ok(())
    }
    #[test]
    fn cascading_into_burst_lightning_offers_the_kicker_cost_and_the_kicked_spell_deals_four()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF])
                .mana_pool(mana![6, R, G])
                .library([BURST_LIGHTNING, GRIZZLY_BEARS]),
            P2,
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

        game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
        assert!(
            game.pending_choice().is_some(),
            "118.9d: the kicker additional cost is offered for the free cast (601.2b)"
        );
        game.play([p1.accept()])?;
        assert!(
            game.pending_choice().is_some(),
            "601.2c: the kicked spell's target is asked after the kicker answer"
        );
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        game.tick();
        assert!(
            game.stack().has(BURST_LIGHTNING),
            "the cascaded spell is on the stack"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "118.9d: the {{4}} kicker is paid on top of the free cast"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p2),
            16,
            "702.33d: kicked, Burst Lightning deals 4"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(BLOODBRAID_ELF));
        Ok(())
    }

    #[test]
    fn cascading_spell_with_x_compares_its_mana_value_with_the_chosen_x() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([LET_THE_GALAXY_BURN]).mana_pool(mana![8, R]).library([
                MOUNTAIN,
                FOREST,
                ENDLESS_SWARM,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [burn] = game.player(p1).cards_in(HAND).exactly::<1>(LET_THE_GALAXY_BURN)?;

        game.play([
            p1.cast(burn).choose_number(3).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.accept()])?;
        assert!(
            game.stack().has(ENDLESS_SWARM),
            "202.3e: X is 3 on the stack, so the spell's mana value is 9 and Endless Swarm's 8 is less"
        );
        assert!(!game.stack().has(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn cascading_into_lightning_bolt_under_thalia_charges_the_increase_on_the_free_cast()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF])
                .mana_pool(mana![2, R, G])
                .library([LIGHTNING_BOLT, GRIZZLY_BEARS]),
            P2.battlefield([THALIA_GUARDIAN_OF_THRABEN]),
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

        game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;

        assert_eq!(game.life(p2), 20, "118.9d: the bolt was not cast for free");
        assert!(!game.stack().has(LIGHTNING_BOLT));
        let [bolt] = game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
        assert!(
            game.last_rejection().is_some(),
            "118.9d/732.1: the unpayable increased cost returns the cast"
        );
        let _ = bolt;
        Ok(())
    }

    #[test]
    #[ignore = "known bug: cascade compares with Let the Galaxy Burn's mana value after it left the stack (X counts 0), so it casts Grizzly Bears instead of Endless Swarm; expected: 608.2h (the object's last known information, here mana value 9 with X 3); fix: read the last known mana value of the cascading spell"]
    fn cascade_after_its_x_spell_was_countered() -> TestResult {
        use crate::HAND;
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([LET_THE_GALAXY_BURN]).mana_pool(mana![8, R]).library([
                MOUNTAIN,
                FOREST,
                ENDLESS_SWARM,
                GRIZZLY_BEARS,
            ]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [burn] = game.player(p1).cards_in(HAND).exactly::<1>(LET_THE_GALAXY_BURN)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(burn).choose_number(3).pass_priority()])?;
        let [on_stack] = game.stack().exactly::<1>(LET_THE_GALAXY_BURN)?;
        game.play([
            p2.cast(cancel).targeting(on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
        assert!(
            game.stack().has(ENDLESS_SWARM),
            "608.2h: the last known mana value is 9"
        );
        Ok(())
    }
}

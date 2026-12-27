use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::Resolve;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::logic;
use vocabulary::logic::event::Event as _;
use vocabulary::terms;

/// 701.13a To exile an object, move it to the exile zone from wherever it is. See rule 406,
/// “Exile.”
///
/// # Notes
///
/// Exiling from the top of a library until a card matching a filter turns up is that move
/// repeated from the top (702.85a: “exile cards from the top of your library until you exile a
/// nonland card whose mana value is less than this spell’s mana value”). The cards are exiled
/// in library order and the matching card stops the exile. The follow-up is applied once the
/// cards are in exile, with every exiled card, so its “that card” is the last of them
/// (`ArgRef::ExiledLast`) and the ones still in exile when the part that puts them on the
/// bottom is applied are the ones that weren't cast (`ArgRef::ExiledNotCast`).
///
/// What follows a cast in the follow-up waits for it: when the first instruction of the
/// follow-up announces a cast during resolution (608.2g), the instructions after it are held
/// in the same hold the untargeted choice and search use
/// (`ResolutionMayState::answer_choose`, 608.2c) and applied when `Did<CastDuringResolution>`
/// reports the cast's end (601.2i, or 732.1's returned cast, or a declined may, all
/// `cast: false`): the cards still in exile then are the ones that weren't cast (702.85a:
/// “Then put all cards exiled this way that weren’t cast on the bottom of your library in a
/// random order”). The follow-up's first instruction is read with the last card exiled as
/// its viewpoint (“that card”), so a conditional cast reads that card's mana value against
/// this spell's. With no cast announced — no card turned up, or the cast's condition
/// failed — the rest applies at once.
pub fn r701_13a_exile_from_top() -> ScheduleConfigs<ScheduleSystem> {
    (exile_until_found, offer_the_follow_up, put_rest_after_cast).chain()
}

fn current(left_zone: &Query<&zones::LeftZone>, mut card: Entity) -> Entity {
    while let Ok(next) = left_zone.get(card) {
        card = **next;
    }
    card
}

fn in_exile(lookup: &zones::ZoneLookup, in_zones: &Query<&zones::InZone>, card: Entity) -> bool {
    in_zones.get(card).is_ok_and(|zone| lookup.contains(EXILE, **zone))
}

fn exile_until_found(
    mut exiles: MessageReader<Resolve<events::ExileFromTop>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_exiles: MessageWriter<Did<events::ExileFromTop>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingExilesFromTop>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for exile in exiles.read() {
        let exile = (**exile).clone();
        let (Some(library), Some(exile_zone)) = (
            lookup.find(terms::ZoneName::from(exile.zone), Some(exile.player)),
            lookup.find(EXILE, None),
        ) else {
            did_exiles.write(Did(events::ExileFromTop {
                exiled: Vec::new(),
                ..exile.clone()
            }));
            if may.answer_choose(exile.spell) {
                resolutions.write(stack::Resolution(exile.spell));
            }
            continue;
        };
        let context = events::AbilityContext {
            spell_or_ability: exile.source,
        };
        let mut exiled_cards: Vec<Entity> = Vec::new();
        if let Ok(library_cards) = contents.get(library) {
            for card in library_cards.iter().copied() {
                exiled_cards.push(card);
                if answers.eval(&exile.until, &context, Some(card)) {
                    break;
                }
            }
        }
        bevy::log::debug!(
            target: "verdigris::701.13a",
            player = ?exile.player,
            source = ?exile.source,
            zone = ?exile.zone,
            exiled_cards = exiled_cards.len(),
            "701.13a: exiling from the top of the library until a card matches"
        );
        for card in &exiled_cards {
            moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: *card,
                to: exile_zone,
                from: Some(library),
                cause: events::ExileFromTop::ID,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            }));
        }
        did_exiles.write(Did(events::ExileFromTop {
            exiled: exiled_cards.clone(),
            ..exile.clone()
        }));
        if exiled_cards.is_empty() {
            if may.answer_choose(exile.spell) {
                resolutions.write(stack::Resolution(exile.spell));
            }
            continue;
        }
        pending.push(stack::PendingExileFromTop {
            spell: exile.spell,
            source: exile.source,
            player: exile.player,
            cause: exile.cause,
            exiled: exiled_cards,
            then: exile.then.as_deref().cloned(),
            rest: None,
            found: None,
        });
    }
}

fn split_first(effect: &logic::Effect) -> (logic::Effect, Option<logic::Effect>) {
    let Some(second) = effect.follow_ups.first().cloned().flatten() else {
        return (effect.clone(), None);
    };
    let rest = logic::Effect {
        kind: second,
        follow_ups: [
            effect.follow_ups.get(1).cloned().flatten(),
            effect.follow_ups.get(2).cloned().flatten(),
            effect.follow_ups.get(3).cloned().flatten(),
            None,
        ],
        then: effect.then.clone(),
        target: None,
        affected: None,
        duration: effect.duration,
        may: None,
        object: None,
    };
    let mut first = effect.clone();
    first.follow_ups = [None, None, None, None];
    first.then = None;
    (first, Some(rest))
}

fn apply_effect(
    effect: &logic::Effect,
    source: Entity,
    player: terms::PlayerId,
    cause: rules::EventId,
    created: Vec<Entity>,
    answers: &rules::Rules,
    commands: &mut Commands,
) {
    let event = events::AbilityContext {
        spell_or_ability: source,
    };
    let mut context = rules::EffectContext::for_event(&event, answers, &[], &[]);
    context.source = source;
    context.controller = player;
    context.cause = cause;
    let context = context.with_created(created);
    rules::EffectPerformer.perform_and_write(effect, &context, commands, &[]);
}

const fn nothing() -> logic::Effect {
    logic::Effect {
        kind: terms::EffectKind::Nothing,
        follow_ups: [None, None, None, None],
        then: None,
        target: None,
        affected: None,
        duration: terms::Duration::Instant,
        may: None,
        object: None,
    }
}

fn offer_the_follow_up(
    mut pending: ResMut<stack::PendingExilesFromTop>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
    answers: rules::Rules,
) {
    let mut index = 0;
    while index < pending.len() {
        let Some(entry) = pending.get(index).cloned() else {
            break;
        };
        if entry.rest.is_some() {
            index = index.saturating_add(1);
            continue;
        }
        let currents: Vec<Entity> =
            entry.exiled.iter().map(|card| current(&left_zone, *card)).collect();
        if !currents.iter().all(|card| in_exile(&lookup, &in_zones, *card)) {
            index = index.saturating_add(1);
            continue;
        }
        pending.remove(index);
        let Some(then) = entry.then.clone() else {
            continue;
        };
        let (first, rest) = split_first(&then);
        let event = events::AbilityContext {
            spell_or_ability: entry.source,
        };
        let mut context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
        context.source = entry.source;
        context.controller = entry.player;
        context.cause = entry.cause;
        let context = context.with_created(currents.clone());
        let context = rules::EffectContext {
            battlefield_target: currents.last().copied(),
            ..context
        };
        let outputs = rules::EffectPerformer.perform(&first, &context);
        let cast_announced = outputs.iter().any(|output| {
            matches!(
                output,
                rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(_))
            )
        });
        bevy::log::debug!(
            target: "verdigris::701.13a",
            source = ?entry.source,
            spell = ?entry.spell,
            cast_announced,
            held_rest = rest.is_some(),
            "701.13a: applying the follow-up once the cards are in exile"
        );
        for output in outputs {
            let _ = output.write(&mut commands, &[]);
        }
        match (cast_announced, &rest) {
            (true, Some(rest)) => {
                let may = may.as_mut();
                may.choose_pending = Some(entry.spell);
                may.pending = Some(entry.spell);
                may.choose_rest = Some(rest.clone());
                may.choose_outstanding = 1;
                pending.push(stack::PendingExileFromTop {
                    then: None,
                    rest: Some(rest.clone()),
                    found: currents.last().copied(),
                    ..entry
                });
            }
            (false, Some(rest)) => {
                apply_effect(
                    rest,
                    entry.source,
                    entry.player,
                    entry.cause,
                    currents,
                    &answers,
                    &mut commands,
                );
            }
            _ => {}
        }
    }
}

fn chain_contains(left_zone: &Query<&zones::LeftZone>, mut card: Entity, target: Entity) -> bool {
    loop {
        if card == target {
            return true;
        }
        match left_zone.get(card) {
            Ok(previous) => card = **previous,
            Err(_) => return false,
        }
    }
}

fn put_rest_after_cast(
    mut casts: MessageReader<Did<events::CastDuringResolution>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingExilesFromTop>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
    answers: rules::Rules,
) {
    for cast in casts.read() {
        let cast = (**cast).clone();
        let Some(position) = pending.iter().position(|entry| {
            entry.rest.is_some()
                && entry.source == cast.source
                && entry.player == cast.player
                && entry.found.is_some_and(|found| chain_contains(&left_zone, cast.card, found))
        }) else {
            continue;
        };
        let entry = pending.remove(position);
        let Some(rest) = entry.rest.clone() else {
            continue;
        };
        let not_cast: Vec<Entity> = entry
            .exiled
            .iter()
            .map(|card| current(&left_zone, *card))
            .filter(|card| in_exile(&lookup, &in_zones, *card))
            .collect();
        bevy::log::debug!(
            target: "verdigris::701.13a",
            source = ?entry.source,
            spell = ?entry.spell,
            cast = cast.cast,
            not_cast = not_cast.len(),
            "701.13a: the cast is finished, putting the cards that weren't cast on the bottom after it"
        );
        apply_effect(
            &rest,
            entry.source,
            entry.player,
            entry.cause,
            not_cast,
            &answers,
            &mut commands,
        );
        let may = may.as_mut();
        if may.choose_pending == Some(entry.spell) {
            may.choose_rest = Some(nothing());
        }
        if may.answer_choose(entry.spell) {
            resolutions.write(stack::Resolution(entry.spell));
        }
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
        assert!(
            game.player(p1).cards_in(EXILE).has(MOUNTAIN),
            "702.85a: 'Then put…' follows the cast (601.2i), so the rest is not on the bottom while the cast is still being paid for"
        );
        assert!(
            game.player(p1).cards_in(EXILE).has(FOREST),
            "702.85a: the rest waits in exile until the cast is finished"
        );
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

        game.tick();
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
        assert!(
            game.last_rejection().is_some(),
            "118.9d/732.1: the unpayable increased cost returns the cast"
        );
        game.tick();
        game.tick();
        assert!(
            game.player(p1).cards_in(LIBRARY).has(LIGHTNING_BOLT),
            "702.85a/732.1: a cast that was returned wasn't cast, so the bolt is put on the bottom with the rest"
        );
        Ok(())
    }

    #[test]
    fn cascade_with_no_matching_card_puts_all_exiled_cards_on_the_bottom() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BLOODBRAID_ELF]).mana_pool(mana![2, R, G]).library([MOUNTAIN, FOREST]),
            P2,
        ]);
        let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

        game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.pending_choice().is_none(),
            "702.85a: no nonland card with a smaller mana value turned up, so no cast is offered"
        );
        assert!(game.stack().has(BLOODBRAID_ELF));
        assert!(
            game.player(p1).cards_in(LIBRARY).has(MOUNTAIN),
            "702.85a: all cards exiled this way that weren't cast go on the bottom"
        );
        assert!(game.player(p1).cards_in(LIBRARY).has(FOREST));
        assert_eq!(game.player(p1).cards_in(EXILE).count(), 0);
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

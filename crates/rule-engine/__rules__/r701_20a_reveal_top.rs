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
use vocabulary::logic;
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
/// Revealing from the top of a library (400.1, 401.5) shows the top N cards; the cards stay
/// in the library (701.20b: “Revealing a card doesn't cause it to leave the zone it's in”)
/// and no revealed marker is kept (as in `r701_23a_r701_23b_r701_23e_search`): the revealed
/// set is the pending record below until the follow-up is applied. The follow-up's pick is
/// asked here, among the revealed cards matching the reveal's filter (702.60a: “with the
/// same name as this spell”), up to all of them; the follow-up is then applied with the
/// picked cards as its chosen objects (`ArgRef::RevealedChosen`), so a cast instruction in
/// it casts exactly those. What follows a cast in the follow-up waits for every cast the
/// pick announced: it is held in the same hold the untargeted choice and search use
/// (`ResolutionMayState::answer_choose`, 608.2c) and applied when each
/// `Did<CastDuringResolution>` has reported the cast's end (601.2i, or 732.1's returned
/// cast), with the revealed cards still in the library then as the ones that weren't cast
/// (`ArgRef::RevealedNotCast`, 702.60a: “then put all revealed cards not cast this way on
/// the bottom of your library in any order”). A reveal of an empty library applies nothing
/// and releases the hold at once. The “you may reveal” (702.60a) is the may that announced
/// this reveal, applied before the reveal happens.
pub fn r701_20a_reveal_top() -> ScheduleConfigs<ScheduleSystem> {
    (reveal_the_cards, take_the_pick_answer, put_rest_after_casts).chain()
}

fn current(left_zone: &Query<&zones::LeftZone>, mut card: Entity) -> Entity {
    while let Ok(next) = left_zone.get(card) {
        card = **next;
    }
    card
}

fn in_library(
    lookup: &zones::ZoneLookup,
    in_zones: &Query<&zones::InZone>,
    zone: terms::Zone,
    player: terms::PlayerId,
    card: Entity,
) -> bool {
    lookup
        .find(terms::ZoneName::from(zone), Some(player))
        .is_some_and(|library| in_zones.get(card).is_ok_and(|held| **held == library))
}

fn not_cast(
    entry: &stack::PendingRevealTop,
    lookup: &zones::ZoneLookup,
    in_zones: &Query<&zones::InZone>,
    left_zone: &Query<&zones::LeftZone>,
) -> Vec<Entity> {
    entry
        .revealed
        .iter()
        .map(|card| current(left_zone, *card))
        .filter(|card| in_library(lookup, in_zones, entry.zone, entry.player, *card))
        .collect()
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

struct FollowUp {
    source: Entity,
    player: terms::PlayerId,
    cause: rules::EventId,
    created: Vec<Entity>,
    agreed: bool,
}

impl FollowUp {
    fn perform(&self, effect: &logic::Effect, answers: &rules::Rules, commands: &mut Commands) {
        let _ = self.perform_counting_casts(effect, answers, commands);
    }

    fn perform_counting_casts(
        &self,
        effect: &logic::Effect,
        answers: &rules::Rules,
        commands: &mut Commands,
    ) -> u32 {
        let event = events::AbilityContext {
            spell_or_ability: self.source,
        };
        let mut context = rules::EffectContext::for_event(&event, answers, &[], &[]);
        context.source = self.source;
        context.controller = self.player;
        context.cause = self.cause;
        context.agreed = self.agreed;
        let context = context.with_created(self.created.clone());
        let outputs = rules::EffectPerformer.perform(effect, &context);
        let casts = outputs
            .iter()
            .filter(|output| {
                matches!(
                    output,
                    rules::EffectOutput::Event(rules::AnyEvent::CastDuringResolution(_))
                )
            })
            .count();
        for output in outputs {
            let _ = output.write(commands, &[]);
        }
        u32::try_from(casts).unwrap_or(u32::MAX)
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
    entry: &stack::PendingRevealTop,
    chosen: Vec<Entity>,
    may: &mut stack::ResolutionMayState,
    resolutions: &mut MessageWriter<stack::Resolution>,
    pending: &mut stack::PendingRevealsFromTop,
    commands: &mut Commands,
    lookup: &zones::ZoneLookup,
    in_zones: &Query<&zones::InZone>,
    left_zone: &Query<&zones::LeftZone>,
    answers: &rules::Rules,
) {
    let Some(then) = entry.then.clone() else {
        release(may, resolutions, entry.spell);
        return;
    };
    let (first, rest) = split_first(&then);
    let cast = FollowUp {
        source: entry.source,
        player: entry.player,
        cause: entry.cause,
        created: chosen,
        agreed: true,
    };
    let casts = cast.perform_counting_casts(&first, answers, commands);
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
            let remaining = not_cast(entry, lookup, in_zones, left_zone);
            FollowUp {
                source: entry.source,
                player: entry.player,
                cause: entry.cause,
                created: remaining,
                agreed: false,
            }
            .perform(rest, answers, commands);
            release(may, resolutions, entry.spell);
        }
        (0, None) => release(may, resolutions, entry.spell),
        (outstanding, rest) => {
            may.choose_pending = Some(entry.spell);
            may.pending = Some(entry.spell);
            may.choose_rest = Some(rest.clone().unwrap_or_else(nothing));
            may.choose_outstanding = outstanding;
            pending.push(stack::PendingRevealTop {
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
    mut pending: ResMut<stack::PendingRevealsFromTop>,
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
        let entry = stack::PendingRevealTop {
            spell: reveal.spell,
            source: reveal.source,
            player: reveal.player,
            cause: reveal.cause,
            zone: reveal.zone,
            revealed: revealed.clone(),
            then: reveal.then.as_deref().cloned(),
            rest: None,
            outstanding: 0,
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
    mut pending: ResMut<stack::PendingRevealsFromTop>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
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
            entry.rest.is_none()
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
            &left_zone,
            &answers,
        );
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

fn put_rest_after_casts(
    mut casts: MessageReader<Did<events::CastDuringResolution>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut pending: ResMut<stack::PendingRevealsFromTop>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for cast in casts.read() {
        let cast = (**cast).clone();
        let Some(position) = pending.iter().position(|entry| {
            entry.outstanding > 0
                && entry.source == cast.source
                && entry.player == cast.player
                && entry.revealed.iter().any(|card| chain_contains(&left_zone, cast.card, *card))
        }) else {
            continue;
        };
        let Some(entry) = pending.get_mut(position) else {
            continue;
        };
        entry.outstanding = entry.outstanding.saturating_sub(1);
        let finished = entry.outstanding == 0;
        let spell = entry.spell;
        if !finished {
            let _ = may.answer_choose(spell);
            continue;
        }
        let entry = pending.remove(position);
        let remaining = not_cast(&entry, &lookup, &in_zones, &left_zone);
        bevy::log::debug!(
            target: "verdigris::701.20a",
            source = ?entry.source,
            spell = ?entry.spell,
            cast = cast.cast,
            not_cast = remaining.len(),
            "701.20a: every cast is finished, putting the revealed cards that weren't cast on the bottom after them"
        );
        if let Some(rest) = &entry.rest {
            FollowUp {
                source: entry.source,
                player: entry.player,
                cause: entry.cause,
                created: remaining,
                agreed: false,
            }
            .perform(rest, &answers, &mut commands);
        }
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
    fn ripple_casts_two_revealed_cards_with_the_same_name_without_paying() -> TestResult {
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
        let [top_flame, second_flame] =
            game.player(p1).cards_in(LIBRARY).exactly::<2>(SURGING_FLAME)?;

        game.play([
            p1.cast(flame).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.accept()])?;
        game.act(
            p1,
            actions::Action::Choose(vec![top_flame.into(), second_flame.into()]),
        )?;
        for _ in 0..40 {
            if game.target_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.target_choice().is_some(),
            "702.60a: the first rippled card's target is asked"
        );
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        for _ in 0..40 {
            if game.target_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.target_choice().is_some(),
            "702.60a: the second rippled card's target is asked too"
        );
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        game.tick();
        assert_eq!(
            game.stack().count(),
            3,
            "original and both rippled Surging Flames on the stack"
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
            vec!["Grizzly Bears", "Mountain", "Forest"],
            "702.60a: both matching cards were cast, so only the non-matching revealed cards go on the bottom"
        );

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2, "both rippled spells trigger ripple");
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.life(p2), 18);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.life(p2), 16);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.life(p2), 14);
        assert!(game.moved(top_flame).to(GRAVEYARD).of(p1));
        assert!(game.moved(second_flame).to(GRAVEYARD).of(p1));
        assert!(game.moved(flame).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn a_rippled_cast_returned_by_an_unpayable_increase_joins_the_cards_put_on_the_bottom()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SURGING_FLAME]).mana_pool(mana![1, R, 1]).library([
                SURGING_FLAME,
                MOUNTAIN,
                FOREST,
                ISLAND,
                GRIZZLY_BEARS,
            ]),
            P2.battlefield([THALIA_GUARDIAN_OF_THRABEN]),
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
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        assert_eq!(
            game.life(p2),
            20,
            "118.9d: the rippled flame was not cast for free"
        );
        assert_eq!(
            game.stack().matching(SURGING_FLAME).len(),
            1,
            "only the original Surging Flame is on the stack"
        );
        assert!(
            game.last_rejection().is_some(),
            "118.9d/732.1: the unpayable increased cost returns the cast"
        );
        game.tick();
        game.tick();
        assert!(
            game.player(p1).cards_in(LIBRARY).has(SURGING_FLAME),
            "702.60a/732.1: a cast that was returned wasn't cast this way, so its card goes on the bottom with the rest"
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
            vec![
                "Grizzly Bears",
                "Surging Flame",
                "Mountain",
                "Forest",
                "Island"
            ],
            "702.60a: all revealed cards not cast this way go on the bottom in revealed order"
        );
        Ok(())
    }
}

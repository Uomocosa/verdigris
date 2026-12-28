use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use std::collections::BTreeSet;

use vocabulary::logic;
use vocabulary::terms;

use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 701.20e Some effects instruct a player to look at one or more cards. Looking at a card follows
/// the same rules as revealing a card, except that the card is shown only to the specified player.
///
/// # Notes
///
/// The look is an event of its own (`events::LookAtTop`). The player who looks picks one of the
/// looked-at cards (“one of them”, the `LOOK` choice, exactly one, from the top N in library
/// order); the follow-up is then applied once, with the picked card first and the others after
/// it (`ArgRef::LookedOne`, `ArgRef::LookedRest`). Whether the rest are shuffled is the
/// follow-up put's own word (702.75a “in a random order”, 701.24a), not the look's: the look
/// hands the follow-up the picked card first and the others after it, in library order. The
/// follow-up waits for the pick through the same
/// hold as the untargeted choice (`ResolutionMayState::answer_choose`, 608.2c): nothing after the
/// look resolves before the pick is answered. The resolving ability's linked pair (607.1) rides
/// on the look event and its pick check (`LookAtTop::pair`, `LookCheck::pair`), so an exile in
/// the follow-up records its own link (607.2a) even though the stack ability is gone by then.
///
/// A look of an empty library applies nothing and releases the hold at once. The card is shown
/// only to the player who looks (701.20e): the look grants no visibility of its own, and the
/// revealed state of a card (701.20a) is not modelled.
pub fn r701_20e_look_at_top() -> ScheduleConfigs<ScheduleSystem> {
    (ask_which_card, find_picked_card).chain()
}

fn top_cards(
    lookup: &zones::ZoneLookup,
    contents: &Query<&zones::ZoneContents>,
    zone: terms::Zone,
    player: terms::PlayerId,
    count: u32,
) -> Vec<Entity> {
    let Some(library) = lookup.find(terms::ZoneName::from(zone), Some(player)) else {
        return Vec::new();
    };
    let Ok(held) = contents.get(library) else {
        return Vec::new();
    };
    held.iter().copied().take(usize::try_from(count).unwrap_or(usize::MAX)).collect()
}

fn ask_which_card(
    mut looks: MessageReader<Resolve<events::LookAtTop>>,
    mut asks: MessageWriter<actions::Ask>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut did_looks: MessageWriter<Did<events::LookAtTop>>,
    mut may: ResMut<stack::ResolutionMayState>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
) {
    let may = may.as_mut();
    for look in looks.read() {
        let look = (**look).clone();
        let looked = top_cards(&lookup, &contents, look.zone, look.player, look.count);
        bevy::log::debug!(
            target: "verdigris::701.20e",
            player = ?look.player,
            source = ?look.source,
            count = look.count,
            looked = looked.len(),
            "701.20e: look at the top cards"
        );
        if looked.is_empty() {
            did_looks.write(Did(events::LookAtTop {
                looked,
                ..look.clone()
            }));
            if may.answer_choose(look.spell) {
                resolutions.write(stack::Resolution(look.spell));
            }
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::LOOK,
            player: look.player,
            source: Some(look.source),
            among: actions::Candidates::Checked {
                candidates: looked.iter().copied().collect::<BTreeSet<_>>(),
                check: actions::CandidateCheck::Look(Box::new(actions::LookCheck {
                    cause: look.cause,
                    spell: look.spell,
                    count: look.count,
                    zone: look.zone,
                    then: look.then,
                    pair: look.pair,
                    looked,
                })),
            },
            count: actions::Count::exactly(1),
            ordered: false,
        })));
    }
}

fn find_picked_card(
    mut answers: MessageReader<actions::Answered>,
    mut did_looks: MessageWriter<Did<events::LookAtTop>>,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut commands: Commands,
    rules: rules::Rules,
) {
    let may = may.as_mut();
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::LOOK {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let actions::Candidates::Checked {
            check: actions::CandidateCheck::Look(look),
            ..
        } = &choice.among
        else {
            continue;
        };
        let Some(picked) = chosen.first().copied() else {
            continue;
        };
        let source = choice.source.unwrap_or(Entity::PLACEHOLDER);
        let rest: Vec<Entity> =
            look.looked.iter().copied().filter(|card| *card != picked).collect();
        bevy::log::trace!(
            target: "verdigris::701.20e",
            source = ?source,
            picked = ?picked,
            rest = ?rest,
            then_kind = ?look.then.as_deref().map(|then| &then.kind),
            "701.20e: pick answered, applying the follow-up"
        );
        let mut found = vec![picked];
        found.extend(rest);
        if let Some(then) = look.then.as_deref() {
            let pair = look.pair;
            bevy::log::trace!(
                target: "verdigris::607.1",
                spell = ?look.spell,
                source = ?source,
                pair = ?pair,
                "701.20e: applying the look follow-up with the resolving ability's pair"
            );
            apply_then(
                then,
                found,
                source,
                choice.player,
                look.cause,
                pair,
                &rules,
                &mut commands,
            );
        }
        did_looks.write(Did(events::LookAtTop {
            player: choice.player,
            cause: look.cause,
            source,
            spell: look.spell,
            count: look.count,
            zone: look.zone,
            then: look.then.clone(),
            pair: look.pair,
            looked: look.looked.clone(),
        }));
        if may.answer_choose(look.spell) {
            resolutions.write(stack::Resolution(look.spell));
        }
    }
}

fn apply_then(
    then: &logic::Effect,
    found: Vec<Entity>,
    source: Entity,
    player: terms::PlayerId,
    cause: rules::EventId,
    pair: Option<terms::LinkPair>,
    answers: &rules::Rules,
    commands: &mut Commands,
) {
    let event = events::AbilityContext {
        spell_or_ability: source,
    };
    let mut context = rules::EffectContext::for_event(&event, answers, &[], &[]);
    context.source = source;
    context.pair = pair;
    context.controller = player;
    context.cause = cause;
    let context = context.with_created(found);
    rules::EffectPerformer.perform_and_write(then, &context, commands, &[]);
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::LIBRARY;
    use crate::mana;
    use crate::testing::*;

    const LOOK_AND_GAIN: Card = Card {
        name: TestCardName("Look and Gain Seer"),
        definition: || {
            use vocabulary::prelude::*;
            card! {
                cards::creature("Look and Gain Seer", cost![U], pt!(1, 1));
                when(THIS.provided(ENTER), |_| {
                    vocabulary::logic::Effect::from(look_at_top(1, LIBRARY.of(YOU))) & YOU.gain_life(3)
                }),
            }
        },
    };

    #[test]
    fn a_look_followed_by_gaining_life_in_an_enters_trigger_finishes() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([LOOK_AND_GAIN]).mana_pool(mana![U]).library([LIGHTNING_BOLT]),
            P2,
        ]);
        let [seer] = game.player(p1).cards_in(HAND).exactly::<1>(LOOK_AND_GAIN)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(seer).pass_priority(), p2.pass_priority()])?;
        for _ in 0..100 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "701.20e: look at the top card of your library"
        );
        game.play([p1.choose([bolt])])?;
        for _ in 0..100 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority()?;
        }
        assert_eq!(game.stack().count(), 0, "the enters trigger left the stack");
        assert_eq!(
            game.life(p1),
            23,
            "608.2c: the next instruction, gain 3 life, resolves"
        );
        Ok(())
    }
}

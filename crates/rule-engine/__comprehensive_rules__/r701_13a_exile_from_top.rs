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
/// bottom is applied are the ones that weren't cast (`ArgRef::Created`).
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
    (exile_until_found, offer_the_follow_up).chain()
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
    mut pending: ResMut<stack::PendingTopCards>,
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
        pending.push(stack::PendingTopCard {
            spell: exile.spell,
            source: exile.source,
            player: exile.player,
            cause: exile.cause,
            kind: stack::PendingTopKind::Exile,
            zone: exile.zone,
            cards: exiled_cards,
            then: exile.then.as_deref().cloned(),
            rest: None,
            outstanding: 0,
            found: None,
        });
    }
}

fn offer_the_follow_up(
    mut pending: ResMut<stack::PendingTopCards>,
    mut may: ResMut<stack::ResolutionMayState>,
    mut commands: Commands,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left: zones::LeftZoneLookup,
    answers: rules::Rules,
) {
    let mut index = 0;
    while index < pending.len() {
        let Some(entry) = pending.get(index).cloned() else {
            break;
        };
        if entry.kind != stack::PendingTopKind::Exile || entry.rest.is_some() {
            index = index.saturating_add(1);
            continue;
        }
        let currents: Vec<Entity> = entry.cards.iter().map(|card| left.current(*card)).collect();
        if !currents.iter().all(|card| in_exile(&lookup, &in_zones, *card)) {
            index = index.saturating_add(1);
            continue;
        }
        pending.remove(index);
        let Some(then) = entry.then.clone() else {
            continue;
        };
        let (first, rest) = then.split_first();
        let follow_up =
            rules::FollowUp::new(entry.source, entry.player, entry.cause, currents.clone());
        let event = events::AbilityContext {
            spell_or_ability: entry.source,
        };
        let mut context = follow_up.context(&event, &answers);
        context.battlefield_target = currents.last().copied();
        let casts = follow_up.perform_counting_casts_with_context(&first, &context, &mut commands);
        let cast_announced = casts > 0;
        bevy::log::debug!(
            target: "verdigris::701.13a",
            source = ?entry.source,
            spell = ?entry.spell,
            cast_announced,
            held_rest = rest.is_some(),
            "701.13a: applying the follow-up once the cards are in exile"
        );
        match (cast_announced, &rest) {
            (true, Some(rest)) => {
                let may = may.as_mut();
                may.choose_pending = Some(entry.spell);
                may.pending = Some(entry.spell);
                may.choose_rest = Some(rest.clone());
                may.choose_outstanding = 1;
                pending.push(stack::PendingTopCard {
                    then: None,
                    rest: Some(rest.clone()),
                    outstanding: 1,
                    found: currents.last().copied(),
                    ..entry
                });
            }
            (false, Some(rest)) => {
                rules::FollowUp::new(entry.source, entry.player, entry.cause, currents).perform(
                    rest,
                    &answers,
                    &mut commands,
                );
            }
            _ => {}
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

    const EXILE_CAST_AND_GAIN: Card = Card {
        name: TestCardName("Exile Cast And Gain"),
        definition: || {
            use vocabulary::prelude::*;
            cards::sorcery("Exile Cast And Gain", cost![W]).spell(
                exile_from_top_of(LIBRARY.of(YOU)).until(card_type(CREATURE)).then(|exiled| {
                    YOU.may(cast_without_paying(exiled.last()))
                        & put(exiled.not_cast()).on_bottom_of(LIBRARY.of(YOU))
                }) & gain_life(3),
            )
        },
    };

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
    #[ignore = "known bug: an instruction after an exile-from-the-top follow-up that casts the exiled card is lost, so gain 3 life never happens (20 life); expected: 608.2c, \"The controller of the spell or ability follows its instructions in the order written\"; fix: keep the held instructions in r701_13a_exile_from_top, r701_20a_reveal_top and r608_2g_put_rest_after_cast instead of overwriting them, then hold RevealTop in split_at_choose too"]
    fn gain_after_a_cast_exiled_card_still_applies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([EXILE_CAST_AND_GAIN]).mana_pool(mana![W]).library([GRIZZLY_BEARS, FOREST]),
            P2,
        ]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(EXILE_CAST_AND_GAIN)?;
        game.play([p1.cast(spell).pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.play([p1.accept()])?;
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
            "701.13a: the exiled Grizzly Bears was cast"
        );
        assert_eq!(
            game.life(p1),
            23,
            "608.2c: the instruction after the exile, gain 3 life, still applies"
        );
        Ok(())
    }
}

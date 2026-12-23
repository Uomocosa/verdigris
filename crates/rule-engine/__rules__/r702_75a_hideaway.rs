use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, ResMut};

use std::collections::BTreeSet;

use vocabulary::logic::event::Event;

use crate::Attempt;
use crate::Did;
use crate::EXILE;
use crate::EXILED;
use crate::LIBRARY;
use crate::Resolve;
use crate::actions;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

/// 702.75a Hideaway is a triggered ability. “Hideaway N” means “When this permanent enters,
/// look at the top N cards of your library. Exile one of them face down and put the rest on the
/// bottom of your library in a random order. The exiled card gains ‘The player who controls the
/// permanent that exiled this card may look at this card in the exile zone.’”
///
/// # See also
///
/// 702.75b Previously, the rules for the hideaway ability caused the permanent to enter the
/// battlefield tapped, and the number of cards the player looked at was fixed at four. Cards
/// printed before this rules change had the printed text “Hideaway” with no numeral after the
/// word. Those older cards have received errata in the Oracle card reference to have
/// “Hideaway 4” and the additional ability “[This permanent] enters tapped.”
///
/// # Notes
///
/// Looking at the top N is no engine step of its own (the library is a hidden zone whose
/// contents the resolving player is shown through the choice), so this rule asks which one to
/// exile (`HIDEAWAY_CHOOSE`, exactly one of the top N, in library order) and only then moves
/// anything. The exiled card gains its face-down marking ([`EXILED_FACE_DOWN`], 406.3) and its
/// link to this permanent (`EXILED`, 607.2a) as follow-ups of the exile move, so the player who
/// controls this permanent is the one who may look at it in exile (702.75a, 406.3; Scryfall
/// ruling 2022-04-29 extends the look to any player who has controlled the permanent since).
/// The rest are put on the bottom in a random order (seeded `GameRng`, 701.24a), as in cascade
/// (702.85a). What is not modelled is in the keyword file’s `# Notes`: 406.3a’s “has no
/// characteristics”, 406.4’s piles, and any per-player visibility of the face-down card.
///
/// The exile made here records no linked pair (`exiled_by: None`): hideaway's exile is not a
/// linked ability's exile (607.2b), and Watcher for Tomorrow's leave ability still names the
/// card with `linked(..)`. Watcher keeps that form because its ability is the keyword's own
/// leave trigger, not an ability with a printed “the exiled card”; the pair mechanism would
/// need hideaway's triggered ability to be numbered, which is not done yet.
pub fn r702_75a_hideaway() -> ScheduleConfigs<ScheduleSystem> {
    (
        look_at_the_top_and_ask,
        exile_the_chosen_and_bottom_the_rest,
    )
        .chain()
}

const EXILED_FACE_DOWN: vocabulary::terms::Designation =
    vocabulary::keywords::hideaway::EXILED_FACE_DOWN;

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

fn look_at_the_top_and_ask(
    mut hideaways: MessageReader<Resolve<events::Hideaway>>,
    mut asks: MessageWriter<actions::Ask>,
    mut did_hideaways: MessageWriter<Did<events::Hideaway>>,
    mut pending_hideaways: ResMut<stack::PendingHideaways>,
    lookup: zones::ZoneLookup,
    contents: Query<&zones::ZoneContents>,
) {
    for hideaway in hideaways.read() {
        let hideaway = (**hideaway).clone();
        let Some(library) = lookup.find(LIBRARY, Some(hideaway.player)) else {
            continue;
        };
        let looked_at: Vec<Entity> = contents.get(library).map_or_default(|held| {
            held.iter()
                .copied()
                .take(usize::try_from(hideaway.amount).unwrap_or(usize::MAX))
                .collect()
        });
        bevy::log::debug!(
            target: "verdigris::702.75a",
            player = ?hideaway.player,
            source = ?hideaway.source,
            amount = hideaway.amount,
            looked_at = looked_at.len(),
            "702.75a: look at the top N cards of your library"
        );
        if looked_at.is_empty() {
            did_hideaways.write(Did(hideaway));
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: events::HIDEAWAY_CHOOSE,
            player: hideaway.player,
            source: Some(hideaway.source),
            among: actions::Candidates::Fixed(looked_at.iter().copied().collect::<BTreeSet<_>>()),
            count: actions::Count::exactly(1),
            ordered: false,
        })));
        pending_hideaways.push(stack::PendingHideaway {
            player: hideaway.player,
            cause: hideaway.cause,
            source: hideaway.source,
            cards: looked_at,
        });
    }
}

fn exile_the_chosen_and_bottom_the_rest(
    mut answers: MessageReader<actions::Answered>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_hideaways: MessageWriter<Did<events::Hideaway>>,
    mut pending_hideaways: ResMut<stack::PendingHideaways>,
    mut rng: ResMut<rules::GameRng>,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left_zone: Query<&zones::LeftZone>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::HIDEAWAY_CHOOSE {
            continue;
        }
        let Some(position) = pending_hideaways.iter().position(|pending| {
            pending.player == choice.player && Some(pending.source) == choice.source
        }) else {
            continue;
        };
        let pending = pending_hideaways.remove(position);
        let actions::Action::Choose(picked) = &answered.answer else {
            continue;
        };
        let Some(chosen) = picked.first().copied() else {
            continue;
        };
        let (Some(library), Some(exile)) = (
            lookup.find(LIBRARY, Some(pending.player)),
            lookup.find(EXILE, None),
        ) else {
            continue;
        };
        let chosen = current(&left_zone, chosen);
        if let Ok(from) = in_zones.get(chosen).copied() {
            moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: chosen,
                to: exile,
                from: Some(*from),
                cause: events::Hideaway::ID,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: Some(Box::new(
                    vocabulary::card_text::becomes(EXILED_FACE_DOWN).object_from(
                        vocabulary::terms::ArgRef::NewObjectIn {
                            object: events::MoveToZone::OBJECT,
                            zone: events::MoveToZone::TO,
                        },
                    ) & vocabulary::card_text::linked(
                        vocabulary::terms::ArgRef::NewObjectIn {
                            object: events::MoveToZone::OBJECT,
                            zone: events::MoveToZone::TO,
                        },
                        vocabulary::terms::ArgRef::Entity(current(&left_zone, pending.source)),
                        EXILED,
                    ),
                )),
            }));
        }
        let mut rest: Vec<Entity> = pending
            .cards
            .iter()
            .map(|card| current(&left_zone, *card))
            .filter(|card| *card != chosen)
            .collect();
        shuffled(&mut rest, &mut rng);
        bevy::log::debug!(
            target: "verdigris::702.75a",
            player = ?pending.player,
            source = ?pending.source,
            chosen = ?chosen,
            rest = rest.len(),
            "702.75a: exile one face down, put the rest on the bottom in a random order"
        );
        for card in rest {
            if let Ok(from) = in_zones.get(card).copied() {
                moves.write(Attempt(events::MoveToZone {
                    exiled_by: None,
                    object: card,
                    to: library,
                    from: Some(*from),
                    cause: events::Hideaway::ID,
                    counters: Vec::new(),
                    is_entering_tapped: false,
                    enters_face: None,
                    then: None,
                }));
            }
        }
        did_hideaways.write(Did(events::Hideaway {
            player: pending.player,
            cause: pending.cause,
            source: pending.source,
            amount: u32::try_from(pending.cards.len()).unwrap_or(u32::MAX),
        }));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::EXILED;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::zones;

    const EXILED_FACE_DOWN: vocabulary::terms::Designation =
        vocabulary::keywords::hideaway::EXILED_FACE_DOWN;

    #[test]
    fn hideaway_exiles_one_looked_at_card_face_down_and_puts_the_rest_on_the_bottom() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
                MOUNTAIN,
                FOREST,
                ISLAND,
            ]),
            P2,
        ]);
        let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
        for _ in 0..100 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "702.75a: look at the top 4, exile one of them"
        );
        game.play([p1.choose([bolt])])?;
        game.tick();

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
        assert!(
            game.get::<cards::Designations>(*exiled)
                .is_some_and(|held| held.contains(EXILED_FACE_DOWN)),
            "702.75a: exiled face down (406.3)"
        );
        let [watcher_now] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHER_FOR_TOMORROW)?;
        assert_eq!(
            game.get::<cards::LinkedObjects>(*exiled)
                .map_or_else(Vec::new, |linked| linked.linked(EXILED).to_vec()),
            vec![Entity::from(watcher_now)],
            "607.2a/702.75a: linked to the permanent that exiled it, whose controller may look"
        );
        assert!(
            game.is_tapped(watcher_now),
            "702.75b: Watcher for Tomorrow enters tapped (errata to Hideaway 4)"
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
            names.len(),
            4,
            "702.75a: the rest on the bottom, got {names:?}"
        );
        assert_eq!(
            names.first().map(String::as_str),
            Some("Island"),
            "702.75a: the unlooked-at card stays on top, the rest went to the bottom"
        );
        assert!(names.contains(&"Grizzly Bears".to_string()));
        assert!(names.contains(&"Mountain".to_string()));
        assert!(names.contains(&"Forest".to_string()));
        assert!(!names.contains(&"Lightning Bolt".to_string()));
        Ok(())
    }

    #[test]
    fn the_exiled_card_goes_to_its_owners_hand_when_the_hideaway_permanent_leaves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([
                GRIZZLY_BEARS,
                MOUNTAIN,
                FOREST,
                ISLAND,
            ]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
        for _ in 0..100 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        game.play([p1.choose([bears])])?;
        game.tick();
        let [watcher_now] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHER_FOR_TOMORROW)?;

        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(watcher_now).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..100 {
            if game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS) {
                break;
            }
            game.pass_priority()?;
        }
        assert!(game.moved(watcher_now).to(crate::GRAVEYARD).of(p1));
        assert!(
            game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
            "Watcher for Tomorrow: when it leaves, put the exiled card into its owner's hand"
        );
        Ok(())
    }

    #[test]
    fn hideaway_with_fewer_than_n_cards_in_the_library_exiles_one_of_them() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WATCHER_FOR_TOMORROW]).mana_pool(mana![1, U]).library([LIGHTNING_BOLT]),
            P2,
        ]);
        let [watcher] = game.player(p1).cards_in(HAND).exactly::<1>(WATCHER_FOR_TOMORROW)?;
        let [bolt] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(watcher).pass_priority(), p2.pass_priority()])?;
        for _ in 0..100 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority()?;
        }
        assert!(
            game.pending_choice().is_some(),
            "702.75a: look at the top card"
        );
        game.play([p1.choose([bolt])])?;
        game.tick();

        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
        assert!(
            game.get::<cards::Designations>(*exiled)
                .is_some_and(|held| held.contains(EXILED_FACE_DOWN)),
            "702.75a: exiled face down"
        );
        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let remaining = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        assert_eq!(
            remaining.len(),
            0,
            "702.75a: nothing left to put on the bottom"
        );
        Ok(())
    }
}

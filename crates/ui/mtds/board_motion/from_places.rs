use std::collections::HashMap;

use bevy::prelude::Entity;

use crate::BoardSnapshot;
use crate::layout;
use crate::{
    BoardMotion, FLIGHT_MAX_TOTAL_MS, FLIGHT_MS, FLIGHT_STAGGER_MS, FlightMotion, LifeMotion,
    PlacedCard, SLIDE_MS, SlideMotion, TAP_MS, TapMotion, ZoneKind,
};

#[must_use]
pub fn from_places(
    old_places: &[PlacedCard],
    old: &BoardSnapshot,
    new: &BoardSnapshot,
    layout: &layout::BoardLayout,
) -> BoardMotion {
    let mut old_by_origin: HashMap<Entity, PlacedCard> = HashMap::new();
    for place in old_places {
        old_by_origin.insert(place.card.origin_entity, place.clone());
    }
    let new_places = BoardMotion::placements(new, layout);
    let mut flights: Vec<FlightMotion> = Vec::new();
    let mut taps: Vec<TapMotion> = Vec::new();
    let mut slides: Vec<SlideMotion> = Vec::new();
    for place in &new_places {
        let Some(old_place) = old_by_origin.get(&place.card.origin_entity) else {
            continue;
        };
        if old_place.zone != place.zone || old_place.seat != place.seat {
            flights.push(FlightMotion {
                from_card: old_place.card.clone(),
                to_card: place.card.clone(),
                from_zone: old_place.zone,
                from_seat: old_place.seat,
                to_zone: place.zone,
                to_seat: place.seat,
                from_rect: old_place.rect,
                to_rect: place.rect,
                delay_ms: 0,
                duration_ms: FLIGHT_MS,
            });
        } else if place.zone == ZoneKind::Battlefield
            && old_place.card.is_tapped() != place.card.is_tapped()
        {
            let (angle_from, angle_to, grey_from, grey_to) = if place.card.is_tapped() {
                (0.0, layout::TAPPED_CARD_DEG, 0.0, 1.0)
            } else {
                (layout::TAPPED_CARD_DEG, 0.0, 1.0, 0.0)
            };
            taps.push(TapMotion {
                from_card: old_place.card.clone(),
                to_card: place.card.clone(),
                seat: place.seat,
                from_rect: old_place.rect,
                to_rect: place.rect,
                angle_from,
                angle_to,
                grey_from,
                grey_to,
                delay_ms: 0,
                duration_ms: TAP_MS,
            });
        } else if BoardMotion::rects_moved(old_place.rect, place.rect)
            && !(place.zone == ZoneKind::Hand && place.seat == 0)
        {
            slides.push(SlideMotion {
                card: place.card.clone(),
                zone: place.zone,
                seat: place.seat,
                from_rect: old_place.rect,
                to_rect: place.rect,
                delay_ms: 0,
                duration_ms: SLIDE_MS,
            });
        }
    }
    let latest_delay = FLIGHT_MAX_TOTAL_MS.saturating_sub(FLIGHT_MS);
    for (index, flight) in flights.iter_mut().enumerate() {
        let stagger = u32::try_from(index).unwrap_or(u32::MAX).saturating_mul(FLIGHT_STAGGER_MS);
        flight.delay_ms = stagger.min(latest_delay);
    }
    let mut life: Vec<LifeMotion> = Vec::new();
    for (before, after) in old.players.iter().zip(new.players.iter()) {
        if before.life != after.life {
            life.push(LifeMotion {
                player: after.id,
                from: before.life,
                to: after.life,
                delay_ms: 0,
            });
        }
    }
    BoardMotion {
        generation: 0,
        flights,
        taps,
        slides,
        life,
    }
}

#[cfg(test)]
mod tests {
    use crate::EngineHost;
    use crate::layout;
    use crate::testing;
    use testing::{PreviewBoardState, engine_for_preview};

    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&board, &layout),
            &board,
            &board,
            &layout,
        );
        assert_eq!(motion.flights.len(), 0);
    }

    #[test]
    fn a_card_last_seen_in_hand_flies_to_the_battlefield_after_the_stack() {
        use verdigris_rule_engine::HAND;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MockGame, P1, P2};

        use crate::EngineHost;
        use crate::ZoneKind;

        let (game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, FOREST]).hand([GRIZZLY_BEARS]).mana_pool(mana![G, G]),
            P2,
        ]);
        let mut host = EngineHost {
            game,
            players: [p1, p2],
        };
        host.game.tick();
        let before = host.snapshot();
        let bears = before.players[0]
            .hand
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("bears in hand")
            .clone();
        let [held] = host
            .game
            .player(p1)
            .cards_in(HAND)
            .exactly::<1>(verdigris_rule_engine::testing::GRIZZLY_BEARS)
            .expect("one bears in hand");
        let _ = host.game.play([p1.cast(held)]);
        let on_stack = host.snapshot();
        assert!(
            on_stack.players[0].hand.iter().all(|card| card.entity != bears.entity),
            "the mid-flight snapshot has no hand card to match from"
        );
        let _ = host.game.play([p1.pass_priority(), p2.pass_priority()]);
        let on_battlefield = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &on_battlefield,
            &layout,
        );
        assert_eq!(motion.flights.len(), 1, "{motion:?}");
        let flight = &motion.flights[0];
        assert_eq!(flight.from_zone, ZoneKind::Hand);
        assert_eq!(flight.to_zone, ZoneKind::Battlefield);
        assert_eq!(flight.from_rect, layout.hand_card_rect(0, 1));
        assert_eq!(flight.duration_ms, crate::motion::FLIGHT_MS);
        assert_eq!(flight.delay_ms, 0);
    }

    #[test]
    fn a_destroyed_card_flies_from_the_battlefield_to_the_graveyard() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::HAND;
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MURDER, MockGame, P1, P2};

        use crate::ZoneKind;

        let (game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([MURDER]).mana_pool(mana![B, B, B]),
            P2,
        ]);
        let mut host = EngineHost {
            game,
            players: [p1, p2],
        };
        host.game.tick();
        let before = host.snapshot();
        let [murder] =
            host.game.player(p1).cards_in(HAND).exactly::<1>(MURDER).expect("murder in hand");
        let [target] = host
            .game
            .player(p1)
            .cards_in(BATTLEFIELD)
            .exactly::<1>(GRIZZLY_BEARS)
            .expect("bears on the battlefield");
        let _ = host.game.play([
            p1.cast(murder).targeting(target),
            p1.pass_priority(),
            p2.pass_priority(),
        ]);
        let destroyed = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &destroyed,
            &layout,
        );
        let flights: Vec<_> =
            motion.flights.iter().filter(|flight| flight.to_zone == ZoneKind::Graveyard).collect();
        assert_eq!(flights.len(), 2, "{motion:?}");
        let bears = flights
            .iter()
            .find(|flight| flight.to_card.name() == "Grizzly Bears")
            .expect("the destroyed bears fly to the graveyard");
        assert_eq!(bears.from_zone, ZoneKind::Battlefield);
    }

    #[test]
    fn a_tapped_card_turns_in_place() {
        use verdigris_rule_engine::BATTLEFIELD;
        use verdigris_rule_engine::testing::FOREST;

        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let before = host.snapshot();
        let forest = before.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Forest" && !card.is_tapped())
            .expect("an untapped forest");
        let entity = forest.entity;
        let (player, action) = host
            .action_for_click(before.players[0].id, forest, BATTLEFIELD)
            .expect("the forest taps for mana");
        let _ = host.submit(player, action);
        let after = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &after,
            &layout,
        );
        let tap = motion
            .taps
            .iter()
            .find(|tap| tap.to_card.entity == entity)
            .expect("the forest is the tapping card");
        assert_eq!(tap.angle_from, 0.0);
        assert_eq!(tap.angle_to, crate::layout::TAPPED_CARD_DEG);
        assert_eq!(tap.grey_from, 0.0);
        assert_eq!(tap.grey_to, 1.0);
        assert_eq!(tap.duration_ms, crate::motion::TAP_MS);
        let _ = FOREST;
    }

    #[test]
    fn drawn_cards_fly_from_the_library_and_the_opponents_as_backs() {
        use verdigris_rule_engine::testing::{MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        use crate::CardVisibility;
        use crate::EngineHost;
        use crate::ZoneKind;

        let (game, players) = MockGame::builder().turn(2, turns::Step::Upkeep).players([
            P1,
            P2.active().hand([verdigris_rule_engine::testing::FOREST]),
        ]);
        let mut host = EngineHost { game, players };
        let before = host.snapshot();
        for _ in 0..200 {
            let board = host.snapshot();
            if board.step == turns::Step::PrecombatMain
                && board.active_player == board.players[0].id
            {
                break;
            }
            host.pass_all();
        }
        let after = host.snapshot();
        assert_eq!(after.step, turns::Step::PrecombatMain);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &after,
            &layout,
        );
        let drawn: Vec<_> = motion
            .flights
            .iter()
            .filter(|flight| {
                flight.from_zone == ZoneKind::Library && flight.to_zone == ZoneKind::Hand
            })
            .collect();
        assert_eq!(drawn.len(), 2, "{motion:?}");
        let opponent =
            drawn.iter().find(|flight| flight.to_seat == 1).expect("the opponent drew a card");
        assert_eq!(
            opponent.to_card.visibility,
            CardVisibility::Back,
            "hidden information stays hidden (400.2): the flight is a back"
        );
        let own = drawn.iter().find(|flight| flight.to_seat == 0).expect("own draw");
        assert_eq!(own.to_card.visibility, CardVisibility::Front);
    }

    #[test]
    fn nothing_moves_for_a_reordered_hand_or_an_unrelated_board() {
        use bevy::prelude::Entity;
        use verdigris_rule_engine::testing::GRIZZLY_BEARS;

        use testing::{PreviewBoardState, PreviewCard, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let before = host.snapshot();
        let mut reordered = before.clone();
        reordered.players[0].hand.reverse();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &reordered,
            &layout,
        );
        assert_eq!(
            motion.flights.len() + motion.taps.len() + motion.slides.len(),
            0
        );

        let mut unrelated = before;
        for (index, card) in unrelated.players[0].hand.iter_mut().enumerate() {
            let fresh = PreviewCard::new((GRIZZLY_BEARS.definition)())
                .entity(Entity::from_bits(
                    700_000u64.saturating_add(u64::try_from(index).unwrap_or(u64::MAX)),
                ))
                .origin(Entity::from_bits(
                    700_000u64.saturating_add(u64::try_from(index).unwrap_or(u64::MAX)),
                ))
                .build();
            *card = fresh;
        }
        let first = unrelated.players[0].hand.clone();
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&reordered, &layout),
            &reordered,
            &unrelated,
            &layout,
        );
        assert_eq!(motion.flights.len() + motion.taps.len(), 0);
        assert_ne!(first.len(), 0);
    }

    #[test]
    fn many_flights_stagger_forty_apart_within_four_hundred() {
        use bevy::prelude::Entity;
        use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

        use crate::ZoneKind;
        use testing::{PreviewBoardState, PreviewCard, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let before = host.snapshot();
        let mut old = before.clone();
        let mut played = before;
        old.players[0].hand = (0..6u64)
            .map(|index| {
                PreviewCard::new((GRIZZLY_BEARS.definition)())
                    .entity(Entity::from_bits(800_000 + index))
                    .origin(Entity::from_bits(800_000 + index))
                    .build()
            })
            .collect();
        played.players[0].hand = Vec::new();
        played.players[0].battlefield = (0..6u64)
            .map(|index| {
                PreviewCard::new((GRIZZLY_BEARS.definition)())
                    .entity(Entity::from_bits(810_000 + index))
                    .origin(Entity::from_bits(800_000 + index))
                    .build()
            })
            .collect();
        let _ = FOREST;
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion = BoardMotion::from_places(
            &BoardMotion::placements(&old, &layout),
            &old,
            &played,
            &layout,
        );
        assert_eq!(motion.flights.len(), 6, "{motion:?}");
        assert!(motion.flights.iter().all(|flight| flight.to_zone == ZoneKind::Battlefield));
        let delays: Vec<u32> = motion.flights.iter().map(|flight| flight.delay_ms).collect();
        assert_eq!(delays, vec![0, 40, 80, 120, 160, 160]);
        assert!(motion.total_ms() <= crate::motion::FLIGHT_MAX_TOTAL_MS);
    }
}

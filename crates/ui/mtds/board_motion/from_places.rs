use std::collections::HashMap;

use crate::View;
use crate::layout;
use crate::{
    BoardMotion, FLIGHT_MAX_TOTAL_MS, FLIGHT_MS, FLIGHT_STAGGER_MS, FlightMotion, LifeMotion,
    PlacedCard, SLIDE_MS, TAP_MS, TapMotion, ZoneKind,
};

#[must_use]
pub fn from_places(
    old_places: &[PlacedCard],
    old: &View,
    new: &View,
    layout: &layout::BoardLayout,
) -> BoardMotion {
    let mut old_by_origin: HashMap<u64, PlacedCard> = HashMap::new();
    for place in old_places {
        old_by_origin.insert(place.card.origin_id, place.clone());
    }
    let new_places = BoardMotion::placements(new, layout);
    let mut flights: Vec<FlightMotion> = Vec::new();
    let mut taps: Vec<TapMotion> = Vec::new();
    let mut slide_places: Vec<(PlacedCard, PlacedCard)> = Vec::new();
    for place in &new_places {
        let Some(old_place) = old_by_origin.get(&place.card.origin_id) else {
            continue;
        };
        if old_place.zone != place.zone || old_place.seat != place.seat {
            flights.push(BoardMotion::flight_for(
                old_place,
                place,
                old,
                new,
                &new_places,
                old_places,
            ));
        } else if place.zone == ZoneKind::Battlefield
            && old_place.card.is_tapped() != place.card.is_tapped()
        {
            let (angle_from, angle_to, grey_from, grey_to) = if place.card.is_tapped() {
                (0.0, layout::TAPPED_CARD_DEG, 0.0, 1.0)
            } else {
                (layout::TAPPED_CARD_DEG, 0.0, 1.0, 0.0)
            };
            let duration_ms = if BoardMotion::rects_moved(old_place.rect, place.rect) {
                SLIDE_MS
            } else {
                TAP_MS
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
                to_members: BoardMotion::pile_members(&new_places, old_places, place),
                to_slot_index: place.slot_index,
                to_slot_count: place.slot_count,
                delay_ms: 0,
                duration_ms,
            });
        }
    }
    let covered = BoardMotion::covered_origins(&flights, &taps);
    for place in &new_places {
        if covered.contains(&place.card.origin_id) {
            continue;
        }
        let Some(old_place) = old_by_origin.get(&place.card.origin_id) else {
            continue;
        };
        if BoardMotion::rects_moved(old_place.rect, place.rect)
            && !(place.zone == ZoneKind::Hand && place.seat == 0)
            && (place.zone != ZoneKind::Graveyard && place.zone != ZoneKind::Library
                || BoardMotion::pile_top_count(new, place) > 0)
        {
            slide_places.push((old_place.clone(), place.clone()));
        }
    }
    let slides = BoardMotion::grouped_slides(slide_places);
    let latest_delay = FLIGHT_MAX_TOTAL_MS.saturating_sub(FLIGHT_MS);
    for (index, flight) in flights.iter_mut().enumerate() {
        let stagger = u32::try_from(index).unwrap_or(u32::MAX).saturating_mul(FLIGHT_STAGGER_MS);
        flight.delay_ms = stagger.min(latest_delay);
    }
    let mut life: Vec<LifeMotion> = Vec::new();
    for (before, after) in old.players.iter().zip(new.players.iter()) {
        if before.life != after.life {
            life.push(LifeMotion {
                player: after.seat,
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
    use crate::View;
    use crate::layout;
    use crate::testing;
    use bevy::prelude::Entity;
    use testing::{PreviewBoardState, engine_for_preview};

    use crate::BoardMotion;

    #[test]
    fn test_usage() {
        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        let on_stack = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        assert!(
            on_stack.players[0].hand.iter().all(|card| card.id != bears.id),
            "the mid-flight snapshot has no hand card to match from"
        );
        let _ = host.game.play([p1.pass_priority(), p2.pass_priority()]);
        let on_battlefield = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        let destroyed = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        use verdigris_rule_engine::testing::FOREST;

        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let snapshot = host.snapshot(0);
        let forest = snapshot.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Forest" && !card.is_tapped())
            .expect("an untapped forest");
        let entity = forest.entity.to_bits();
        let _ = host.submit(
            host.players[0],
            verdigris_rule_engine::actions::Action::ActivateManaAbility {
                source: forest.entity,
                produces: verdigris_rule_engine::cards::ManaType::from(
                    verdigris_rule_engine::cards::Color::Green,
                ),
            },
        );
        let after = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
            .find(|tap| tap.to_card.id == entity)
            .expect("the forest is the tapping card");
        assert_eq!(tap.angle_from, 0.0);
        assert_eq!(tap.angle_to, crate::layout::TAPPED_CARD_DEG);
        assert_eq!(tap.grey_from, 0.0);
        assert_eq!(tap.grey_to, 1.0);
        assert_eq!(tap.duration_ms, crate::motion::SLIDE_MS);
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
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        for _ in 0..200 {
            let board = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
            if board.step == turns::Step::PrecombatMain
                && board.active_seat == board.players[0].seat
            {
                break;
            }
            host.pass_all();
        }
        let after = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        use verdigris_rule_engine::testing::GRIZZLY_BEARS;

        use testing::{PreviewBoardState, PreviewCard, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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
        use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS};

        use crate::ZoneKind;
        use testing::{PreviewBoardState, PreviewCard, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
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

    #[test]
    fn a_card_that_slides_and_taps_does_both() {
        use crate::testing::{PreviewBoardState, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        let forest_at = |bits: u64, tapped: bool| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::testing::PreviewCard;

            let card = PreviewCard::new((FOREST.definition)())
                .entity(Entity::from_bits(bits))
                .origin(Entity::from_bits(bits));
            if tapped {
                card.tapped().build()
            } else {
                card.build()
            }
        };
        old.players[0].battlefield = vec![forest_at(920_001, false), forest_at(920_002, false)];
        new.players[0].battlefield = vec![forest_at(920_002, false), forest_at(920_001, true)];
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion =
            BoardMotion::from_places(&BoardMotion::placements(&old, &layout), &old, &new, &layout);
        let tap = motion
            .taps
            .iter()
            .find(|tap| tap.to_card.origin_id == 920_001)
            .expect("the forest that tapped");
        assert_eq!(tap.duration_ms, crate::motion::SLIDE_MS, "{motion:?}");
        assert!(BoardMotion::rects_moved(tap.from_rect, tap.to_rect));
        assert_eq!(BoardMotion::angle_at(tap, crate::motion::TAP_MS), 12.0);
        assert_eq!(BoardMotion::grey_at(tap, crate::motion::TAP_MS), 1.0);
        assert_ne!(
            BoardMotion::tap_rect_at(tap, crate::motion::TAP_MS),
            tap.to_rect,
            "at 160 ms the turn is done but the slide is still going"
        );
        assert_eq!(
            BoardMotion::tap_rect_at(tap, crate::motion::SLIDE_MS),
            tap.to_rect
        );
    }

    #[test]
    fn a_sliding_tapped_card_keeps_its_angle() {
        use verdigris_rule_engine::testing::{FOREST, MOUNTAIN};

        use crate::testing::{PreviewBoardState, PreviewCard, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        let forest_at = |bits: u64, tapped: bool| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::testing::PreviewCard;

            let card = PreviewCard::new((FOREST.definition)())
                .entity(Entity::from_bits(bits))
                .origin(Entity::from_bits(bits));
            if tapped {
                card.tapped().build()
            } else {
                card.build()
            }
        };
        old.players[0].battlefield = vec![forest_at(930_001, true), forest_at(930_002, false)];
        let mountain = PreviewCard::new((MOUNTAIN.definition)())
            .entity(Entity::from_bits(930_003))
            .origin(Entity::from_bits(930_003))
            .build();
        new.players[0].battlefield = vec![
            mountain,
            forest_at(930_001, true),
            forest_at(930_002, false),
        ];
        let _ = FOREST;
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion =
            BoardMotion::from_places(&BoardMotion::placements(&old, &layout), &old, &new, &layout);
        let tapped_slide = motion
            .slides
            .iter()
            .find(|slide| slide.card.origin_id == 930_001)
            .expect("the tapped forest slides");
        assert_eq!(tapped_slide.angle_degrees, layout::TAPPED_CARD_DEG);
        assert!(motion.taps.iter().all(|tap| tap.to_card.origin_id != 930_001));
        let plain_slide = motion
            .slides
            .iter()
            .find(|slide| slide.card.origin_id == 930_002)
            .expect("the untapped forest slides");
        assert_eq!(plain_slide.angle_degrees, 0.0);
    }

    #[test]
    fn a_land_pile_slides_as_one_pile() {
        use crate::testing::{PreviewBoardState, engine_for_preview};

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        let forest_at = |bits: u64, tapped: bool| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::testing::PreviewCard;

            let card = PreviewCard::new((FOREST.definition)())
                .entity(Entity::from_bits(bits))
                .origin(Entity::from_bits(bits));
            if tapped {
                card.tapped().build()
            } else {
                card.build()
            }
        };
        old.players[0].battlefield =
            (0..4u64).map(|index| forest_at(940_001 + index, false)).collect::<Vec<_>>();
        let mut grown = old.players[0].battlefield.clone();
        grown.push(forest_at(940_005, false));
        new.players[0].battlefield = grown;
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion =
            BoardMotion::from_places(&BoardMotion::placements(&old, &layout), &old, &new, &layout);
        let piles: Vec<_> = motion.slides.iter().filter(|slide| slide.members.len() >= 2).collect();
        assert_eq!(piles.len(), 1, "{motion:?}");
        assert_eq!(piles[0].members.len(), 4);
        assert_eq!(piles[0].card.origin_id, 940_001);
        assert!(piles[0].members.iter().all(|member| member.from_rect != member.to_rect));
    }

    #[test]
    fn a_land_played_onto_a_pile_carries_the_pile() {
        use crate::ZoneKind;
        use crate::testing::{PreviewBoardState, engine_for_preview};
        let forests = |specs: &[(u64, bool)]| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::CardView;
            use crate::testing::PreviewCard;

            specs
                .iter()
                .map(|(bits, tapped)| {
                    let card = PreviewCard::new((FOREST.definition)())
                        .entity(Entity::from_bits(*bits))
                        .origin(Entity::from_bits(*bits));
                    let built: CardView = if *tapped {
                        card.tapped().build()
                    } else {
                        card.build()
                    };
                    built
                })
                .collect::<Vec<CardView>>()
        };

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        old.players[0].battlefield =
            forests(&[(950_001, false), (950_002, false), (950_003, false)]);
        old.players[0].hand = forests(&[(950_004, false)]);
        new.players[0].battlefield = forests(&[
            (950_001, false),
            (950_002, false),
            (950_003, false),
            (950_004, false),
        ]);
        new.players[0].hand = Vec::new();
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let old_places = BoardMotion::placements(&old, &layout);
        let motion = BoardMotion::from_places(&old_places, &old, &new, &layout);
        let flight = motion
            .flights
            .iter()
            .find(|flight| flight.to_card.origin_id == 950_004)
            .expect("the played forest flies");
        assert_eq!(flight.to_zone, ZoneKind::Battlefield);
        assert_eq!(flight.to_slot_count, 4, "{motion:?}");
        assert_eq!(flight.to_slot_index, 3);
        assert_eq!(flight.to_members.len(), 3);
        assert_eq!(
            flight.to_members.iter().map(|member| member.slot_index).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        let new_places = BoardMotion::placements(&new, &layout);
        for member in &flight.to_members {
            let before = old_places
                .iter()
                .find(|place| place.card.origin_id == member.card.origin_id)
                .expect("member before");
            assert_eq!(member.from_rect, before.rect);
            let after = new_places
                .iter()
                .find(|place| place.card.origin_id == member.card.origin_id)
                .expect("member after");
            assert_eq!(member.to_rect, after.rect);
        }
        assert_eq!(motion.slides.len(), 0, "{motion:?}");
        let hidden = motion.hidden_for(0);
        for member in &flight.to_members {
            assert!(hidden.contains(&member.card.id));
        }
        assert!(hidden.contains(&flight.to_card.id));
    }

    #[test]
    fn a_forest_tapping_out_of_a_pile_leaves_the_pile_behind() {
        use crate::testing::{PreviewBoardState, engine_for_preview};
        let forests = |specs: &[(u64, bool)]| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::CardView;
            use crate::testing::PreviewCard;

            specs
                .iter()
                .map(|(bits, tapped)| {
                    let card = PreviewCard::new((FOREST.definition)())
                        .entity(Entity::from_bits(*bits))
                        .origin(Entity::from_bits(*bits));
                    let built: CardView = if *tapped {
                        card.tapped().build()
                    } else {
                        card.build()
                    };
                    built
                })
                .collect::<Vec<CardView>>()
        };

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        old.players[0].battlefield = forests(&[
            (960_001, false),
            (960_002, false),
            (960_003, false),
            (960_004, false),
        ]);
        new.players[0].battlefield = forests(&[
            (960_001, true),
            (960_002, false),
            (960_003, false),
            (960_004, false),
        ]);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion =
            BoardMotion::from_places(&BoardMotion::placements(&old, &layout), &old, &new, &layout);
        let tap = motion
            .taps
            .iter()
            .find(|tap| tap.to_card.origin_id == 960_001)
            .expect("the forest that tapped out of the pile");
        assert_eq!(tap.to_slot_count, 1, "{motion:?}");
        assert_eq!(tap.to_members.len(), 0);
        let pile_slide = motion
            .slides
            .iter()
            .find(|slide| slide.members.len() == 3)
            .expect("the pile of three slides as one");
        assert_eq!(pile_slide.members.len(), 3);
    }

    #[test]
    fn a_forest_tapping_into_the_tapped_pile_carries_the_pile() {
        use crate::testing::{PreviewBoardState, engine_for_preview};
        let forests = |specs: &[(u64, bool)]| {
            use verdigris_rule_engine::testing::FOREST;

            use crate::CardView;
            use crate::testing::PreviewCard;

            specs
                .iter()
                .map(|(bits, tapped)| {
                    let card = PreviewCard::new((FOREST.definition)())
                        .entity(Entity::from_bits(*bits))
                        .origin(Entity::from_bits(*bits));
                    let built: CardView = if *tapped {
                        card.tapped().build()
                    } else {
                        card.build()
                    };
                    built
                })
                .collect::<Vec<CardView>>()
        };

        let mut host = engine_for_preview(PreviewBoardState::Opening);
        let mut old = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let mut new = old.clone();
        old.players[0].battlefield = forests(&[
            (970_001, true),
            (970_002, true),
            (970_003, true),
            (970_004, false),
        ]);
        new.players[0].battlefield = forests(&[
            (970_001, true),
            (970_002, true),
            (970_003, true),
            (970_004, true),
        ]);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let motion =
            BoardMotion::from_places(&BoardMotion::placements(&old, &layout), &old, &new, &layout);
        let tap = motion
            .taps
            .iter()
            .find(|tap| tap.to_card.origin_id == 970_004)
            .expect("the forest that tapped into the pile");
        assert_eq!(tap.to_slot_count, 4, "{motion:?}");
        assert_eq!(tap.to_slot_index, 3);
        assert_eq!(tap.to_members.len(), 3);
        assert_eq!(
            tap.to_members.iter().map(|member| member.slot_index).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert_eq!(motion.slides.len(), 0, "{motion:?}");
        let hidden = motion.hidden_for(0);
        for member in &tap.to_members {
            assert!(hidden.contains(&member.card.id));
        }
    }
}

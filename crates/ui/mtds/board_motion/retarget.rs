use crate::BoardSnapshot;
use crate::layout;
use crate::{BoardMotion, PlacedCard};

#[must_use]
pub fn retarget(
    state: &BoardMotion,
    old_places: &[PlacedCard],
    old: &BoardSnapshot,
    new: &BoardSnapshot,
    layout: &layout::BoardLayout,
    elapsed_ms: u32,
) -> BoardMotion {
    let fresh = BoardMotion::from_places(old_places, old, new, layout);
    state.continued(fresh, new, layout, elapsed_ms)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::mana;
    use verdigris_rule_engine::testing::{FOREST, GRIZZLY_BEARS, MURDER, MockGame, P1, P2};
    use verdigris_rule_engine::{BATTLEFIELD, HAND};

    use crate::EngineHost;
    use crate::layout;
    use crate::{BoardMotion, ZoneKind};

    #[test]
    fn test_usage() {
        let (game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, FOREST])
                .hand([GRIZZLY_BEARS, MURDER])
                .mana_pool(mana![G, G, G, B, B, B]),
            P2,
        ]);
        let mut host = EngineHost {
            game,
            players: [p1, p2],
        };
        host.game.tick();
        let before = host.snapshot(0);
        let [bears] =
            host.game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS).expect("bears in hand");
        let _ = host.game.play([p1.cast(bears), p1.pass_priority(), p2.pass_priority()]);
        let played = host.snapshot(0);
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
        let destroyed = host.snapshot(0);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let first = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &played,
            &layout,
        );
        assert_eq!(first.flights.len(), 1, "{first:?}");
        assert_eq!(first.flights[0].to_zone, ZoneKind::Battlefield);
        let mid = BoardMotion::flight_rect_at(&first.flights[0], 120);
        let second = BoardMotion::retarget(
            &first,
            &BoardMotion::placements(&played, &layout),
            &played,
            &destroyed,
            &layout,
            120,
        );
        assert_eq!(second.flights.len(), 2, "{second:?}");
        let bears = second
            .flights
            .iter()
            .find(|flight| flight.to_card.name() == "Grizzly Bears")
            .expect("the bears flight retargets to the graveyard");
        assert_eq!(bears.to_zone, ZoneKind::Graveyard);
        assert!((bears.from_rect.x - mid.x).abs() < 0.01);
        assert!((bears.from_rect.y - mid.y).abs() < 0.01);
        assert_eq!(bears.delay_ms, 120);
        assert_eq!(second.generation, first.generation + 1);
    }

    #[test]
    fn a_second_life_change_continues_from_the_shown_number() {
        use crate::LifeMotion;

        let player = {
            use verdigris_rule_engine::testing::GRIZZLY_BEARS;

            use crate::testing::PreviewCard;

            PreviewCard::new((GRIZZLY_BEARS.definition)()).build().entity
        };
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let mut host = EngineHost::new_two_player();
        let board = host.snapshot(0);
        let state = BoardMotion {
            life: vec![LifeMotion {
                player,
                from: 20,
                to: 17,
                delay_ms: 0,
            }],
            ..BoardMotion::default()
        };
        let fresh = BoardMotion {
            life: vec![LifeMotion {
                player,
                from: 17,
                to: 14,
                delay_ms: 0,
            }],
            ..BoardMotion::default()
        };
        let shown = BoardMotion::life_at(&state.life[0], 150);
        let continued = state.continued(fresh, &board, &layout, 150);
        assert_eq!(continued.life.len(), 1, "{continued:?}");
        assert_eq!(continued.life[0].from, shown);
        assert_eq!(continued.life[0].delay_ms, 150);
        assert_eq!(BoardMotion::life_at(&continued.life[0], 150), shown);
        assert_eq!(BoardMotion::life_at(&continued.life[0], 450), 14);
        let _ = &mut host;
    }
}

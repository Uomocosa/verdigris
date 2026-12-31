use std::cell::{Cell, RefCell};

use gpui::{App, Context, WeakEntity, Window};
use verdigris_rule_engine::zones;

use crate::testing;
use crate::views;
use crate::{BoardView, CardView};

thread_local! {
    static LIVE_FRAME: Cell<usize> = const { Cell::new(0) };
    static FRAME: Cell<usize> = const { Cell::new(0) };
    static KIND: Cell<testing::MotionKind> = const { Cell::new(testing::MotionKind::Play) };
    static VIEW: RefCell<Option<WeakEntity<BoardView>>> = const { RefCell::new(None) };
}

pub struct PreviewMotion;

#[rustfmt::skip]
impl PreviewMotion {
    pub fn reset_play() { Self::reset(testing::MotionKind::Play) }
    pub fn reset_tap() { Self::reset(testing::MotionKind::Tap) }
    pub fn reset_destroy() { Self::reset(testing::MotionKind::Destroy) }
    pub fn reset_draw() { Self::reset(testing::MotionKind::Draw) }
    pub fn reset_pulse() { Self::reset(testing::MotionKind::Pulse) }
    pub fn reset_life() { Self::reset(testing::MotionKind::Life) }
    pub fn reset_land() { Self::reset(testing::MotionKind::Land) }
    pub fn capture(view: WeakEntity<BoardView>) { VIEW.with(|stored| *stored.borrow_mut() = Some(view)) }
}

impl PreviewMotion {
    pub fn live_elapsed_ms() -> u32 {
        let frame = LIVE_FRAME.with(Cell::get);
        u32::try_from(frame.saturating_mul(33)).unwrap_or(u32::MAX)
    }

    pub fn apply_live(window: &mut Window, cx: &mut App) {
        cx.set_reduce_motion(false);
        LIVE_FRAME.with(|stored| stored.set(stored.get().saturating_add(1)));
        window.refresh();
    }

    pub fn apply(window: &mut Window, cx: &mut App) {
        let _ = Self::view().map(|view| {
            view.update(cx, |view, cx| {
                cx.set_reduce_motion(false);
                view.use_virtual_clock();
                view.tick_virtual_clock();
                Self::at_frame(view, cx, Self::kind(), Self::frame_next());
            })
        });
        window.refresh();
    }
}

impl PreviewMotion {
    pub(crate) fn reset(kind: testing::MotionKind) {
        KIND.with(|stored| stored.set(kind));
        FRAME.with(|stored| stored.set(0));
        VIEW.with(|stored| *stored.borrow_mut() = None);
    }

    pub(crate) fn frame_next() -> usize {
        let current = FRAME.with(Cell::get);
        FRAME.with(|stored| stored.set(current.saturating_add(1)));
        current
    }

    pub(crate) fn at_frame(
        view: &mut BoardView,
        cx: &mut Context<BoardView>,
        kind: testing::MotionKind,
        frame: usize,
    ) {
        match (kind, frame) {
            (testing::MotionKind::Play, 40) => {
                Self::click_named(view, cx, 0, zones::ZoneName::Hand, "Grizzly Bears");
            }
            (testing::MotionKind::Play, 52 | 58) => view.pass_priority(cx),
            (testing::MotionKind::Tap, 40) => Self::click_forest(view, cx),
            (testing::MotionKind::Destroy, 40) => Self::play_murder(view, cx),
            (testing::MotionKind::Draw, 40) => Self::draw_own(view, cx),
            (testing::MotionKind::Draw, 82) => Self::draw_opponent(view, cx),
            (testing::MotionKind::Life, 40) => Self::play_bolt(view, cx),
            (testing::MotionKind::Land, 40) => {
                Self::click_named(view, cx, 0, zones::ZoneName::Hand, "Forest");
            }
            _ => {}
        }
    }

    pub(crate) fn play_murder(view: &mut BoardView, cx: &mut Context<BoardView>) {
        let players = view.game.host_mut().players;
        let _ = Self::murder_of(view, players)
            .map(|(murder, spider)| Self::cast_murder(view, cx, players, murder, spider));
    }

    pub(crate) fn play_bolt(view: &mut BoardView, cx: &mut Context<BoardView>) {
        let players = view.game.host_mut().players;
        let cast = Self::bolt_of(view, players).map(|bolt| (players, bolt));
        let _ = cast.map(|(players, bolt)| Self::cast_bolt(view, cx, players, bolt));
    }

    pub(crate) fn bolt_of(
        view: &mut BoardView,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
    ) -> Option<verdigris_rule_engine::testing::TestCard> {
        use verdigris_rule_engine::testing::LIGHTNING_BOLT;
        use verdigris_rule_engine::zones;

        view.game
            .host_mut()
            .game
            .player(players[0])
            .cards_in(zones::ZoneName::Hand)
            .exactly::<1>(LIGHTNING_BOLT)
            .ok()
            .map(|[bolt]| bolt)
    }

    pub(crate) fn cast_bolt(
        view: &mut BoardView,
        cx: &mut Context<BoardView>,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
        bolt: verdigris_rule_engine::testing::TestCard,
    ) {
        let _ = view.game.host_mut().game.play([
            players[0].cast(bolt).targeting(players[1]),
            players[0].pass_priority(),
            players[1].pass_priority(),
        ]);
        view.refresh_from_source();
        cx.notify();
    }

    pub(crate) fn murder_of(
        view: &mut BoardView,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
    ) -> Option<(
        verdigris_rule_engine::testing::TestCard,
        verdigris_rule_engine::testing::TestCard,
    )> {
        let murder = view
            .game
            .host_mut()
            .game
            .player(players[0])
            .cards_in(zones::ZoneName::Hand)
            .exactly::<1>(verdigris_rule_engine::testing::MURDER)
            .ok()
            .map(|[murder]| murder);
        let spider = view
            .game
            .host_mut()
            .game
            .player(players[1])
            .cards_in(zones::ZoneName::Battlefield)
            .exactly::<1>(verdigris_rule_engine::testing::GIANT_SPIDER)
            .ok()
            .map(|[spider]| spider);
        murder.zip(spider)
    }

    pub(crate) fn cast_murder(
        view: &mut BoardView,
        cx: &mut Context<BoardView>,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
        murder: verdigris_rule_engine::testing::TestCard,
        spider: verdigris_rule_engine::testing::TestCard,
    ) {
        let _ = view.game.host_mut().game.play([
            players[0].cast(murder).targeting(spider),
            players[0].pass_priority(),
            players[1].pass_priority(),
        ]);
        view.refresh_from_source();
        cx.notify();
    }

    pub(crate) fn draw_own(view: &mut BoardView, _cx: &mut Context<BoardView>) {
        let players = view.game.host_mut().players;
        let _ = view.game.host_mut().game.play([
            players[0].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
            players[1].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
        ]);
        view.refresh_from_source();
    }

    pub(crate) fn draw_opponent(view: &mut BoardView, _cx: &mut Context<BoardView>) {
        let players = view.game.host_mut().players;
        let _ = view.game.host_mut().game.play([
            players[0].end_turn(),
            players[1].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
        ]);
        view.refresh_from_source();
    }

    pub(crate) fn click_named(
        view: &mut BoardView,
        cx: &mut Context<BoardView>,
        seat: usize,
        zone: zones::ZoneName,
        name: &str,
    ) {
        let found = Self::cards(view, seat, zone)
            .into_iter()
            .find(|card| card.name() == name && !card.is_tapped());
        if let Some(card) = found {
            let target = views::CardClickTarget {
                card,
                player: u32::try_from(seat).unwrap_or(u32::MAX),
                zone,
            };
            view.click_card(&target, cx);
        }
    }

    pub(crate) fn cards(view: &BoardView, seat: usize, zone: zones::ZoneName) -> Vec<CardView> {
        let player = &view.view.players[seat];
        match zone {
            zones::ZoneName::Hand => player.hand.clone(),
            zones::ZoneName::Battlefield => player.battlefield.clone(),
            zones::ZoneName::Graveyard => player.graveyard.clone(),
            _ => Vec::new(),
        }
    }
}

#[rustfmt::skip]
impl PreviewMotion {
    pub(crate) fn kind() -> testing::MotionKind { KIND.with(Cell::get) }
    pub(crate) fn view() -> Option<WeakEntity<BoardView>> { VIEW.with(|stored| stored.borrow().clone()) }
    pub(crate) fn click_forest(view: &mut BoardView, cx: &mut Context<BoardView>) { Self::click_named(view, cx, 0, zones::ZoneName::Battlefield, "Forest") }
}

#[cfg(test)]
mod tests {
    use crate::testing;

    use super::PreviewMotion;

    #[test]
    fn test_usage() {
        PreviewMotion::reset(testing::MotionKind::Play);
        PreviewMotion::reset_pulse();
        assert_eq!(PreviewMotion::kind(), testing::MotionKind::Pulse);
    }
}

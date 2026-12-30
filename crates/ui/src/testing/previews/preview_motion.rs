use std::cell::{Cell, RefCell};

use gpui::{App, Context, WeakEntity, Window};
use verdigris_rule_engine::zones;

use crate::testing;
use crate::{BoardView, CardSnapshot};

thread_local! {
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
    pub fn capture(view: WeakEntity<BoardView>) { VIEW.with(|stored| *stored.borrow_mut() = Some(view)) }
}

impl PreviewMotion {
    pub fn apply_live(window: &mut Window, cx: &mut App) {
        cx.set_reduce_motion(false);
        window.refresh();
    }

    pub fn apply(window: &mut Window, cx: &mut App) {
        let frame = Self::frame_next();
        let _ = Self::view()
            .map(|view| view.update(cx, |view, cx| Self::at_frame(view, cx, Self::kind(), frame)));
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
            (testing::MotionKind::Play, 18) => {
                Self::click_named(view, cx, 0, zones::ZoneName::Hand, "Grizzly Bears");
            }
            (testing::MotionKind::Play, 24 | 30) => view.pass_priority(cx),
            (testing::MotionKind::Tap, 18) => Self::click_forest(view, cx),
            (testing::MotionKind::Destroy, 18) => Self::play_murder(view, cx),
            (testing::MotionKind::Draw, 18) => Self::draw_own(view, cx),
            (testing::MotionKind::Draw, 34) => Self::draw_opponent(view, cx),
            _ => {}
        }
    }

    pub(crate) fn play_murder(view: &mut BoardView, cx: &mut Context<BoardView>) {
        let players = view.engine.players;
        let _ = Self::murder_of(view, players)
            .map(|(murder, spider)| Self::cast_murder(view, cx, players, murder, spider));
    }

    pub(crate) fn murder_of(
        view: &BoardView,
        players: [verdigris_rule_engine::testing::TestPlayer; 2],
    ) -> Option<(
        verdigris_rule_engine::testing::TestCard,
        verdigris_rule_engine::testing::TestCard,
    )> {
        let murder = view
            .engine
            .game
            .player(players[0])
            .cards_in(zones::ZoneName::Hand)
            .exactly::<1>(verdigris_rule_engine::testing::MURDER)
            .ok()
            .map(|[murder]| murder);
        let spider = view
            .engine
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
        let _ = view.engine.game.play([
            players[0].cast(murder).targeting(spider),
            players[0].pass_priority(),
            players[1].pass_priority(),
        ]);
        view.refresh(None, cx);
    }

    pub(crate) fn draw_own(view: &mut BoardView, cx: &mut Context<BoardView>) {
        let players = view.engine.players;
        let _ = view.engine.game.play([
            players[0].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
            players[1].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
        ]);
        view.refresh(None, cx);
    }

    pub(crate) fn draw_opponent(view: &mut BoardView, cx: &mut Context<BoardView>) {
        let players = view.engine.players;
        let _ = view.engine.game.play([
            players[0].end_turn(),
            players[1].pass_to(verdigris_rule_engine::turns::Step::PrecombatMain),
        ]);
        view.refresh(None, cx);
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
            let player_id = view.snapshot.players[seat].id;
            if let Some((player, action)) = view.engine.action_for_click(player_id, &card, zone) {
                view.apply(player, action, cx);
            }
        }
    }

    pub(crate) fn cards(view: &BoardView, seat: usize, zone: zones::ZoneName) -> Vec<CardSnapshot> {
        let player = &view.snapshot.players[seat];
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

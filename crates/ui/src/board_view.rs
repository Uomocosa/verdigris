use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, Context, FocusHandle, IntoElement, ParentElement, Render, Styled, Window};
use verdigris_rule_engine::actions;
use verdigris_rule_engine::testing;
use verdigris_rule_engine::turns;

use crate::cards;
use crate::layout;
use crate::views::{self, CardClickResolver, CardClickTarget};
use crate::{
    BoardLayout, BoardMotion, CardView, EngineHost, FlightMotion, LifeMotion, MotionClock,
    PileMember, PlacedCard, PlayerView, SlideMotion, TapMotion, View, ZoneKind, constants,
    settings,
};

pub struct BoardView {
    pub engine: EngineHost,
    pub view: View,
    pub motion: BoardMotion,
    pub clock: MotionClock,
    pub motion_layout: BoardLayout,
    pub last_layout: BoardLayout,
    pub last_places: Vec<PlacedCard>,
    pub toast: Option<String>,
    pub hovered: Option<u64>,
    pub is_about_open: bool,
    pub about_focus: Option<FocusHandle>,
    pub is_first_run_open: bool,
    pub first_run_download: settings::DownloadMode,
}

impl From<EngineHost> for BoardView {
    fn from(mut engine: EngineHost) -> Self {
        let board = engine.snapshot(0);
        let view = View::from_snapshot(&board, 0, 0, Vec::new());
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let last_places = BoardMotion::placements(&view, &layout);
        Self {
            engine,
            view,
            motion: BoardMotion::default(),
            clock: MotionClock::default(),
            motion_layout: layout.clone(),
            last_layout: layout,
            last_places,
            toast: None,
            hovered: None,
            is_about_open: false,
            about_focus: None,
            is_first_run_open: false,
            first_run_download: settings::DownloadMode::default(),
        }
    }
}

#[atomic_delegates]
impl Render for BoardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

impl BoardView {
    pub fn apply(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
        cx: &mut Context<Self>,
    ) {
        let rejected = self.engine.submit(player, action);
        self.refresh(rejected, cx);
    }

    pub fn pass_priority(&mut self, cx: &mut Context<Self>) {
        let Some(player) = self.engine.acting_player() else {
            return;
        };
        self.apply(player, actions::Action::PassPriority, cx);
    }

    pub fn next_step(&mut self, cx: &mut Context<Self>) {
        let rejected = self.engine.pass_all();
        self.refresh(rejected, cx);
    }

    pub fn attack_all(&mut self, cx: &mut Context<Self>) {
        let Some(player) = self.engine.acting_player() else {
            return;
        };
        let Some(action) = Self::attack_action(&self.view) else {
            return;
        };
        self.apply(player, action, cx);
    }

    pub fn clear_motion(&mut self) {
        self.motion = BoardMotion::default();
        self.clock.motion_start_us = None;
        self.clock.motion_pending = false;
    }

    pub fn now_us(&mut self) -> u64 {
        let origin = self.clock.real_origin.get_or_insert_with(web_time::Instant::now);
        self.clock
            .virtual_us
            .unwrap_or_else(|| u64::try_from(origin.elapsed().as_micros()).unwrap_or(u64::MAX))
    }

    pub fn motion_elapsed_ms(&mut self) -> u32 {
        let now = self.now_us();
        let started =
            self.clock.motion_start_us.map_or(0, |start| now.saturating_sub(start) / 1000);
        u32::try_from(started).unwrap_or(u32::MAX)
    }

    pub const fn use_virtual_clock(&mut self) {
        if self.clock.virtual_us.is_none() {
            self.clock.virtual_us = Some(0);
        }
    }

    pub fn tick_virtual_clock(&mut self) {
        let current = self.clock.virtual_us.unwrap_or(0).saturating_add(16_667);
        self.clock.virtual_us = Some(current);
    }

    #[must_use]
    pub fn table_path(width: f32, height: f32) -> &'static str {
        if width >= height {
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/table/table-landscape.jpg"
            )
        } else {
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/table/table-portrait.jpg"
            )
        }
    }
}

#[atomic_delegates]
impl BoardView {
    pub fn start_card_image_refresh(&mut self, cx: &Context<Self>) {}
    pub fn click_card(&mut self, target: &CardClickTarget, cx: &mut Context<Self>) {}
    #[must_use]
    pub fn submit(
        &mut self,
        player: testing::TestPlayer,
        action: actions::Action,
    ) -> Option<actions::Rejected> {
    }
    pub fn new_game(&mut self, cx: &mut Context<Self>) {}
    pub fn advance_motion(&mut self, next: &View) {}
}

impl BoardView {
    #[must_use]
    pub(crate) fn inspect_panel(card: &CardView, layout: &BoardLayout) -> AnyElement {
        let mut view = cards::InspectCard::from(card);
        if layout.orientation == layout::Orientation::Portrait {
            view.width = constants::PORTRAIT_INSPECT_CARD_WIDTH * layout.scale;
        }
        view.into_any_element()
    }
}

#[atomic_delegates]
impl BoardView {
    pub(crate) fn refresh(&mut self, rejected: Option<actions::Rejected>, cx: &mut Context<Self>) {}
    pub(crate) fn attack_action(board: &View) -> Option<actions::Action> {}
    pub(crate) fn choice_label(board: &View) -> Option<String> {}
    pub(crate) fn label_for(board: &View, seat: u32) -> String {}
    pub(crate) fn hovered_card(&self) -> Option<CardView> {}
    pub(crate) fn hovered_centre(
        board: &View,
        layout: &BoardLayout,
        card: &CardView,
    ) -> layout::Point {
    }
    pub(crate) fn hovered_rect(
        board: &View,
        layout: &BoardLayout,
        card: &CardView,
    ) -> layout::Rect {
    }
    pub(crate) fn inspect_placement(
        card: &CardView,
        layout: &BoardLayout,
        board: &View,
    ) -> Option<layout::Rect> {
    }
    pub(crate) fn inspect_overlay(
        card: &CardView,
        layout: &BoardLayout,
        board: &View,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn scaled_areas(
        board: &View,
        layout: &BoardLayout,
        on_card_click: &views::CardClickResolver,
        on_hover: &views::HoverResolver,
        hidden: &[Vec<u64>],
        life: &[Option<LifeMotion>],
        life_elapsed_ms: u32,
        pulse_elapsed_ms: u32,
    ) -> (views::PlayerArea, views::PlayerArea) {
    }
    pub(crate) fn player_area(
        board: &View,
        player: &PlayerView,
        on_card_click: CardClickResolver,
        on_hover: views::HoverResolver,
        layout: &BoardLayout,
        is_opponent: bool,
        hidden: Vec<u64>,
        life_motion: Option<LifeMotion>,
        life_elapsed_ms: u32,
        pulse_elapsed_ms: u32,
    ) -> views::PlayerArea {
    }
    pub(crate) fn motion_overlay(
        motion: &BoardMotion,
        elapsed_ms: u32,
        layout: &BoardLayout,
        scale_factor: f32,
        cache: &cards::CardImageCache,
        renderer: &gpui::SvgRenderer,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn action_bar_for(
        view: &BoardView,
        layout: &BoardLayout,
        on_pass: views::ClickHandler,
        on_next: views::ClickHandler,
        on_attack: views::ClickHandler,
    ) -> views::ActionBar {
    }
    pub(crate) fn expire_motion(
        &mut self,
        width: f32,
        height: f32,
    ) -> ([Vec<u64>; 2], [Option<LifeMotion>; 2], u32, u32) {
    }
    pub(crate) fn card_layer(
        card: &CardView,
        zone: ZoneKind,
        rect: layout::Rect,
        angle_degrees: f32,
        pile_count: usize,
        picture_width: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: &gpui::SvgRenderer,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn pile_layer(
        card: &CardView,
        zone: ZoneKind,
        rect: layout::Rect,
        pile_count: usize,
        picture_width: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn flight_layer(
        flight: &FlightMotion,
        elapsed_ms: u32,
        layout: &BoardLayout,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: &gpui::SvgRenderer,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn pile_members_layer(
        members: &[PileMember],
        progress: f32,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: &gpui::SvgRenderer,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn pile_badge_layer(
        members: &[PileMember],
        progress: f32,
        subject_rect: layout::Rect,
        subject_slot_index: usize,
        count: usize,
        layout: &BoardLayout,
    ) -> Option<gpui::AnyElement> {
    }
    pub(crate) fn tap_layer(
        tap: &TapMotion,
        elapsed_ms: u32,
        layout: &BoardLayout,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: &gpui::SvgRenderer,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn group_slide_layer(
        slide: &SlideMotion,
        elapsed_ms: u32,
        layout: &BoardLayout,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: &gpui::SvgRenderer,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn motion_part(
        &mut self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<gpui::AnyElement> {
    }
    pub(crate) fn motion_child(
        view: &BoardView,
        elapsed_ms: u32,
        scale_factor: f32,
        cache: &cards::CardImageCache,
        renderer: &gpui::SvgRenderer,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn start_pulse_timer(&mut self, cx: &Context<Self>) {}
    pub(crate) fn begin_motion_if_pending(&mut self) {}
    pub(crate) fn phase_bar(
        board: &View,
        toast: Option<String>,
        action_bar: views::ActionBar,
        layout: &BoardLayout,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn corners(layout: &BoardLayout) -> gpui::AnyElement {}
    pub(crate) fn edge(layout: &BoardLayout) -> gpui::AnyElement {}
    pub(crate) fn mat(layout: &BoardLayout) -> gpui::AnyElement {}
    pub(crate) fn midline(layout: &BoardLayout) -> gpui::AnyElement {}
    pub(crate) fn table_image(path: &std::path::Path) -> Option<std::sync::Arc<gpui::RenderImage>> {
    }
    pub(crate) fn plate_line(
        text: String,
        colour: u32,
        rect: layout::Rect,
        layout: &layout::BoardLayout,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn marks_rect(
        turn_rect: layout::Rect,
        scale: f32,
        orientation: layout::Orientation,
    ) -> layout::Rect {
    }

    pub(crate) fn phase_mark(index: usize, lit: bool, scale: f32) -> gpui::AnyElement {}

    pub(crate) fn win_overlay(board: &View) -> Option<gpui::AnyElement> {}
    pub(crate) fn about_handlers(cx: &Context<Self>) -> views::AboutHandlers {}
    pub(crate) fn info_button(on_click: views::ClickHandler, layout: &BoardLayout) -> AnyElement {}
    pub(crate) fn new_game_button(
        on_click: views::ClickHandler,
        layout: &BoardLayout,
    ) -> AnyElement {
    }
    pub(crate) fn about_overlay(
        &self,
        cx: &Context<Self>,
        handlers: &views::AboutHandlers,
    ) -> Option<AnyElement> {
    }
    pub(crate) fn first_run_handlers(cx: &Context<Self>) -> views::FirstRunHandlers {}
    pub(crate) fn first_run_overlay(
        &self,
        handlers: &views::FirstRunHandlers,
    ) -> Option<AnyElement> {
    }
    pub(crate) fn finish_first_run(&self, mode: settings::DownloadMode, cx: &mut Context<Self>) {}
}

impl BoardView {
    pub(crate) const fn lit_phase(step: turns::Step) -> usize {
        match step.phase() {
            turns::Phase::Beginning => 0,
            turns::Phase::PrecombatMain => 1,
            turns::Phase::Combat => 2,
            turns::Phase::PostcombatMain => 3,
            turns::Phase::Ending => 4,
        }
    }

    pub(crate) const fn mark_shape(index: usize) -> views::MarkShape {
        match index {
            0 | 4 => views::MarkShape::Diamond,
            2 => views::MarkShape::Cross,
            _ => views::MarkShape::Square,
        }
    }

    pub(crate) const fn step_label(step: turns::Step) -> &'static str {
        match step {
            turns::Step::Untap => "Untap",
            turns::Step::Upkeep => "Upkeep",
            turns::Step::Draw => "Draw",
            turns::Step::PrecombatMain => "Main phase 1",
            turns::Step::BeginningOfCombat => "Beginning of combat",
            turns::Step::DeclareAttackers => "Declare attackers",
            turns::Step::DeclareBlockers => "Declare blockers",
            turns::Step::CombatDamage | turns::Step::SecondCombatDamage => "Combat damage",
            turns::Step::EndOfCombat => "End of combat",
            turns::Step::PostcombatMain => "Main phase 2",
            turns::Step::End => "End step",
            turns::Step::Cleanup => "Cleanup",
        }
    }
}

impl BoardView {
    pub(crate) fn with_opacity(face: gpui::AnyElement, opacity: f32) -> gpui::AnyElement {
        if opacity >= 1.0 {
            face
        } else {
            gpui::div().opacity(opacity).child(face).into_any_element()
        }
    }

    pub(crate) fn corner_for(zone: ZoneKind, width: f32) -> f32 {
        match zone {
            ZoneKind::Battlefield => cards::BattlefieldCard::corner_radius(width),
            _ => width * constants::CARD_CORNER_RATIO,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::{App, AppContext as _, IntoElement as _};
    use lele_gpui_preview::scene::{GpuiScene, GpuiState, GpuiTimeline};
    use lele_preview_core::scene::Kind;
    use verdigris_rule_engine::turns;

    use crate::testing;
    use crate::testing::{PreviewBoardState, PreviewElement};
    use crate::views;
    use crate::{
        BoardLayout, BoardMotion, BoardView, CardView, EngineHost, MotionClock, View, settings,
    };

    #[test]
    fn board_view_ui_png_preview() {
        let config = testing::preview_config(1280, 800);
        let elements: Vec<PreviewElement> = [
            (PreviewBoardState::BusyBoard, "busy board"),
            (PreviewBoardState::Opening, "opening board"),
            (PreviewBoardState::CanAttack, "attack available"),
            (PreviewBoardState::PendingDiscard, "pending discard"),
            (PreviewBoardState::GameOver, "game over"),
            (PreviewBoardState::GroupedLands, "grouped lands"),
            (PreviewBoardState::OpponentPermanents, "opponent permanents"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        })
        .chain([PreviewElement {
            label: "hovered field creature".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::GroupedLands);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let hovered = view
                    .players
                    .first()
                    .and_then(|player| {
                        player.battlefield.iter().find(|card| card.name() == "Grizzly Bears")
                    })
                    .map(|card| card.id);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }])
        .chain(testing::preview_overlay_states())
        .collect();
        let scene = testing::preview_scene("board_view", Kind::App, elements);
        scene.run(&config).expect("board view PNG previews");
    }

    #[test]
    fn board_view_b1_png_preview() {
        let config = testing::preview_config(1280, 800);
        let elements: Vec<PreviewElement> = [
            (PreviewBoardState::BusyBoard, "busy board"),
            (PreviewBoardState::Opening, "opening board"),
            (PreviewBoardState::BusyBoardMany, "busy board many"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("board_view_b1", Kind::App, elements);
        scene.run(&config).expect("B1 board PNG previews");
    }

    #[test]
    fn board_view_b1_hand_hover_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewPointer::reset_board_hand_hover();
        let hover = GpuiScene {
            name: "board_view_b1_hand_hover".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::BusyBoard)).into()
            },
            states: vec![GpuiState {
                label: "hover the busy board hand".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover the busy board hand".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("B1 hand hover MP4 preview");
    }

    #[test]
    fn board_view_b1_wide_png_preview() {
        let config = testing::preview_config(1920, 1080);
        let elements = vec![PreviewElement {
            label: "busy board".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }];
        let scene = testing::preview_scene("board_view_b1_wide", Kind::App, elements);
        scene.run(&config).expect("B1 wide board PNG preview");
    }

    #[test]
    fn board_view_b3_png_preview() {
        let config = testing::preview_config(1280, 800);
        let elements: Vec<PreviewElement> = [
            (PreviewBoardState::PlayableBoard, "busy board"),
            (PreviewBoardState::CanAttack, "declare attackers"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        })
        .chain([PreviewElement {
            label: "opponent priority".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let [player, _] = engine.players;
                let _ = engine.submit(player, verdigris_rule_engine::actions::Action::PassPriority);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }])
        .chain([PreviewElement {
            label: "pending discard".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::PendingDiscard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: Some("That spell needs black mana.".to_owned()),
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }])
        .collect();
        let scene = testing::preview_scene("board_view_b3", Kind::App, elements);
        scene.run(&config).expect("B3 board PNG previews");
    }

    #[test]
    fn board_view_b3_wide_png_preview() {
        let config = testing::preview_config(1920, 1080);
        let elements = vec![PreviewElement {
            label: "busy board".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::PlayableBoard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }];
        let scene = testing::preview_scene("board_view_b3_wide", Kind::App, elements);
        scene.run(&config).expect("B3 wide board PNG preview");
    }

    #[test]
    fn board_view_b1_ultrawide_png_preview() {
        let config = testing::preview_config(2560, 1080);
        let elements = vec![PreviewElement {
            label: "busy board".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }];
        let scene = testing::preview_scene("board_view_b1_ultrawide", Kind::App, elements);
        scene.run(&config).expect("B1 ultrawide board PNG preview");
    }

    #[test]
    fn board_view_portrait_png_preview() {
        let config = testing::preview_config(800, 1280);
        let elements: Vec<PreviewElement> = [
            (PreviewBoardState::BusyBoard, "busy board"),
            (PreviewBoardState::Opening, "opening board"),
            (PreviewBoardState::CanAttack, "attack available"),
            (PreviewBoardState::PendingDiscard, "pending discard"),
            (PreviewBoardState::GameOver, "game over"),
            (PreviewBoardState::GroupedLands, "grouped lands"),
            (PreviewBoardState::OpponentPermanents, "opponent permanents"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        })
        .chain([PreviewElement {
            label: "hovered field creature".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::GroupedLands);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let hovered = view
                    .players
                    .first()
                    .and_then(|player| {
                        player.battlefield.iter().find(|card| card.name() == "Grizzly Bears")
                    })
                    .map(|card| card.id);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }])
        .collect();
        let scene = testing::preview_scene("board_view_portrait", Kind::App, elements);
        scene.run(&config).expect("board view PNG previews");
    }

    #[test]
    fn board_view_b5_png_preview() {
        let config = testing::preview_config(800, 1280);
        let elements: Vec<PreviewElement> = [
            (PreviewBoardState::BusyBoard, "busy board"),
            (PreviewBoardState::BusyBoardMany, "busy board many"),
        ]
        .into_iter()
        .map(|(state, label)| PreviewElement {
            label: label.to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(state);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        })
        .collect();
        let scene = testing::preview_scene("board_view_b5", Kind::App, elements);
        scene.run(&config).expect("B5 portrait board PNG previews");
    }

    #[test]
    fn board_view_b5_1080_png_preview() {
        let config = testing::preview_config(1080, 1920);
        let elements = vec![PreviewElement {
            label: "busy board".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }];
        let scene = testing::preview_scene("board_view_b5_1080", Kind::App, elements);
        scene.run(&config).expect("B5 1080 board PNG preview");
    }

    #[test]
    fn board_view_b5_tall_png_preview() {
        let config = testing::preview_config(720, 1600);
        let elements = vec![PreviewElement {
            label: "busy board".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let snapshot = engine.snapshot(0);
                let view = View::from_snapshot(&snapshot, 0, 0, Vec::new());
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        engine,
                        view,
                        toast: None,
                        hovered: None,
                        is_about_open: false,
                        about_focus: None,
                        is_first_run_open: false,
                        first_run_download: settings::DownloadMode::default(),
                        motion: BoardMotion::default(),
                        clock: MotionClock::default(),
                        motion_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_layout: BoardLayout::from_viewport(1280.0, 800.0),
                        last_places: Vec::new(),
                    })
                    .into();
                view.into_any_element()
            }),
        }];
        let scene = testing::preview_scene("board_view_b5_tall", Kind::App, elements);
        scene.run(&config).expect("B5 tall board PNG preview");
    }

    #[test]
    fn board_view_b5_hand_hover_mp4_preview() {
        let config = testing::preview_config(800, 1280);
        testing::PreviewPointer::reset_board_portrait_hand_hover();
        let hover = GpuiScene {
            name: "board_view_b5_hand_hover".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::BusyBoard)).into()
            },
            states: vec![GpuiState {
                label: "hover the portrait busy board hand".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover the portrait busy board hand".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("B5 portrait hand hover MP4 preview");
    }

    #[test]
    fn board_view_b5_inspect_mp4_preview() {
        let config = testing::preview_config(800, 1280);
        testing::PreviewPointer::reset_board_portrait_creature_hover();
        let hover = GpuiScene {
            name: "board_view_b5_inspect".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::BusyBoard)).into()
            },
            states: vec![GpuiState {
                label: "hover an own portrait creature".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover an own portrait creature".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("B5 portrait inspect MP4 preview");
    }

    #[test]
    fn board_view_b5_inspect_opponent_mp4_preview() {
        let config = testing::preview_config(800, 1280);
        testing::PreviewPointer::reset_board_portrait_opponent_creature_hover();
        let hover = GpuiScene {
            name: "board_view_b5_inspect_opponent".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::BusyBoard)).into()
            },
            states: vec![GpuiState {
                label: "hover an opponent portrait creature".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover an opponent portrait creature".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("B5 portrait opponent inspect MP4 preview");
    }

    #[test]
    fn board_view_b5_inspect_landscape_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewPointer::reset_board_landscape_creature_hover();
        let hover = GpuiScene {
            name: "board_view_b5_inspect_landscape".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::BusyBoard)).into()
            },
            states: vec![GpuiState {
                label: "hover a landscape creature".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover a landscape creature".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("B5 landscape inspect MP4 preview");
    }

    #[test]
    fn board_view_ui_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewPointer::reset_field_hover();
        let hover = GpuiScene {
            name: "board_view_hover".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|_| testing::board_view_for_preview(PreviewBoardState::GroupedLands)).into()
            },
            states: vec![GpuiState {
                label: "hover a field creature".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover a field creature".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("board view hover MP4 preview");
    }

    #[test]
    fn table_path_selects_the_picture_for_the_window() {
        assert!(BoardView::table_path(1280.0, 800.0).ends_with("table-landscape.jpg"));
        assert!(BoardView::table_path(2560.0, 1080.0).ends_with("table-landscape.jpg"));
        assert!(BoardView::table_path(800.0, 1280.0).ends_with("table-portrait.jpg"));
        assert!(BoardView::table_path(800.0, 800.0).ends_with("table-landscape.jpg"));
    }

    #[rstest::rstest]
    #[case(turns::Step::Untap, 0)]
    #[case(turns::Step::Upkeep, 0)]
    #[case(turns::Step::Draw, 0)]
    #[case(turns::Step::PrecombatMain, 1)]
    #[case(turns::Step::BeginningOfCombat, 2)]
    #[case(turns::Step::DeclareAttackers, 2)]
    #[case(turns::Step::DeclareBlockers, 2)]
    #[case(turns::Step::CombatDamage, 2)]
    #[case(turns::Step::SecondCombatDamage, 2)]
    #[case(turns::Step::EndOfCombat, 2)]
    #[case(turns::Step::PostcombatMain, 3)]
    #[case(turns::Step::End, 4)]
    #[case(turns::Step::Cleanup, 4)]
    fn each_step_lights_its_phase_mark(#[case] step: turns::Step, #[case] expected: usize) {
        assert_eq!(BoardView::lit_phase(step), expected);
        assert_eq!(
            BoardView::mark_shape(expected),
            match expected {
                0 | 4 => views::MarkShape::Diamond,
                2 => views::MarkShape::Cross,
                _ => views::MarkShape::Square,
            }
        );
    }

    #[rstest::rstest]
    #[case(turns::Step::Untap, "Untap")]
    #[case(turns::Step::Upkeep, "Upkeep")]
    #[case(turns::Step::Draw, "Draw")]
    #[case(turns::Step::PrecombatMain, "Main phase 1")]
    #[case(turns::Step::BeginningOfCombat, "Beginning of combat")]
    #[case(turns::Step::DeclareAttackers, "Declare attackers")]
    #[case(turns::Step::DeclareBlockers, "Declare blockers")]
    #[case(turns::Step::CombatDamage, "Combat damage")]
    #[case(turns::Step::SecondCombatDamage, "Combat damage")]
    #[case(turns::Step::EndOfCombat, "End of combat")]
    #[case(turns::Step::PostcombatMain, "Main phase 2")]
    #[case(turns::Step::End, "End step")]
    #[case(turns::Step::Cleanup, "Cleanup")]
    fn every_step_has_its_short_name(#[case] step: turns::Step, #[case] expected: &str) {
        assert_eq!(BoardView::step_label(step), expected);
    }

    #[test]
    fn board_view_b4_play_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_play();
        let scene = GpuiScene {
            name: "board_view_b4_play".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = testing::board_view_for_preview(PreviewBoardState::BusyBoard);
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "busy board".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "cast a creature".to_owned(),
                frames: 88,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 play MP4 preview");
    }

    #[test]
    fn board_view_b4_tap_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_tap();
        let scene = GpuiScene {
            name: "board_view_b4_tap".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = testing::board_view_for_preview(PreviewBoardState::BusyBoard);
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "busy board".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "tap a forest".to_owned(),
                frames: 66,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 tap MP4 preview");
    }

    #[test]
    fn board_view_b4_destroy_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_destroy();
        let scene = GpuiScene {
            name: "board_view_b4_destroy".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = BoardView::from(testing::motion_destroy_engine());
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "murder in hand".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "murder the spider".to_owned(),
                frames: 70,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 destroy MP4 preview");
    }

    #[test]
    fn board_view_b4_draw_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_draw();
        let scene = GpuiScene {
            name: "board_view_b4_draw".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = BoardView::from(testing::motion_draw_engine());
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "own upkeep".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "two draws".to_owned(),
                frames: 112,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 draw MP4 preview");
    }

    #[test]
    fn board_view_b4_life_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_life();
        let scene = GpuiScene {
            name: "board_view_b4_life".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = BoardView::from(testing::motion_life_engine());
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "bolt in hand".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "bolt to the face".to_owned(),
                frames: 72,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 life MP4 preview");
    }

    #[test]
    fn board_view_b4_land_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_land();
        let scene = GpuiScene {
            name: "board_view_b4_land".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = BoardView::from(testing::motion_land_engine());
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "forest in hand".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "a forest onto the pile".to_owned(),
                frames: 72,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 land MP4 preview");
    }

    #[test]
    fn board_view_b4_pulse_mp4_preview() {
        let config = testing::preview_config(1280, 800);
        testing::PreviewMotion::reset_pulse();
        let scene = GpuiScene {
            name: "board_view_b4_pulse".to_owned(),
            kind: Kind::App,
            build: |_window: &mut gpui::Window, cx: &mut App| {
                views::Fonts::register(cx);
                cx.new(|cx| {
                    let view = testing::board_view_for_preview(PreviewBoardState::BusyBoard);
                    testing::PreviewMotion::capture(cx.weak_entity());
                    view
                })
                .into()
            },
            states: vec![GpuiState {
                label: "priority with the busy board".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "the priority glow breathes".to_owned(),
                frames: 204,
                fps: 60,
                apply: testing::PreviewMotion::apply,
            }),
        };
        scene.run(&config).expect("B4 pulse MP4 preview");
    }

    #[test]
    fn the_motion_clock_starts_after_the_first_picture_and_skips_late_frames() {
        let host = testing::engine_for_preview(PreviewBoardState::BusyBoard);
        let mut view = BoardView::from(host);
        view.use_virtual_clock();
        let mut next = view.view.clone();
        let mut tapped = next.players[0].battlefield[0].clone();
        tapped.flags |= CardView::IS_TAPPED;
        next.players[0].battlefield[0] = tapped;
        view.advance_motion(&next);
        assert!(
            view.clock.motion_pending,
            "the motion waits for its first picture"
        );
        view.tick_virtual_clock();
        assert_eq!(
            view.motion_elapsed_ms(),
            0,
            "pending means not started, whatever the clock says"
        );
        view.begin_motion_if_pending();
        assert_eq!(view.clock.motion_start_us, Some(16_667));
        assert_eq!(view.motion_elapsed_ms(), 0);
        view.tick_virtual_clock();
        assert_eq!(view.motion_elapsed_ms(), 16);
        view.clock.virtual_us = Some(256_667);
        assert_eq!(view.motion_elapsed_ms(), 240, "a late frame skips ahead");
        let _expired = view.expire_motion(1280.0, 800.0);
        assert!(!view.motion.is_empty(), "still inside the grace window");
        view.clock.virtual_us = Some(60_000_000);
        let _expired = view.expire_motion(1280.0, 800.0);
        assert!(view.motion.is_empty(), "expired after total plus grace");
    }

    #[test]
    fn motion_frame_timing() {
        use std::sync::Arc;
        use std::time::Instant;

        use gpui::SvgRenderer;
        use mirrorworks::Shape;
        use verdigris_rule_engine::BATTLEFIELD;

        use crate::cards::{CardImageCache, CardPicture, TiltedImage};
        use crate::testing::PreviewBoardState;

        fn measure(label: &str, run: u32, mut frame: impl FnMut()) {
            let mut times = Vec::new();
            for _ in 0..30 {
                let started = Instant::now();
                frame();
                times.push(started.elapsed());
            }
            times.sort();
            let median = times[times.len() / 2];
            let worst = *times.last().expect("one frame");
            eprintln!("motion timing run {run} {label}: median {median:?}, worst {worst:?}");
        }

        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let cache = CardImageCache::offline();
        let renderer = SvgRenderer::new(Arc::new(()));
        let mut host = testing::motion_destroy_engine();
        let before = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let players = host.players;
        let entity_named = |cards: &[CardView], name: &str| {
            cards.iter().find(|c| c.name() == name).expect(name).id
        };
        let murder = entity_named(&before.players[0].hand, "Murder");
        let spider = entity_named(&before.players[1].battlefield, "Giant Spider");
        let _ = host.game.play([
            players[0]
                .cast(bevy::prelude::Entity::from_bits(murder))
                .targeting(bevy::prelude::Entity::from_bits(spider)),
            players[0].pass_priority(),
            players[1].pass_priority(),
        ]);
        let after = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new());
        let flight_motion = BoardMotion::from_places(
            &BoardMotion::placements(&before, &layout),
            &before,
            &after,
            &layout,
        );
        let mut tap_host = testing::engine_for_preview(PreviewBoardState::BusyBoard);
        let tap_before = tap_host.snapshot(0);
        let forest = tap_before.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Forest" && !card.is_tapped())
            .expect("a forest")
            .clone();
        let (player, action) = tap_host
            .action_for_click(tap_before.players[0].id, &forest, BATTLEFIELD)
            .expect("tap for mana");
        let _ = tap_host.submit(player, action);
        let tap_before_view = View::from_snapshot(&tap_before, 0, 0, Vec::new());
        let tap_after_view = View::from_snapshot(&tap_host.snapshot(0), 0, 0, Vec::new());
        let tap_motion = BoardMotion::from_places(
            &BoardMotion::placements(&tap_before_view, &layout),
            &tap_before_view,
            &tap_after_view,
            &layout,
        );
        let mut untapped = tap_motion.taps.first().expect("a tap motion").to_card.clone();
        untapped.flags &= !CardView::IS_TAPPED;
        let plain_source = CardPicture::try_from_card(&untapped, &cache)
            .and_then(|picture| picture.picture(Shape::Battlefield, 220))
            .expect("plain picture");
        let shadow = TiltedImage::shadow_source(&plain_source, 110.0, false).expect("shadow");
        for degrees in 0..=12 {
            let _ = TiltedImage::rotated(&plain_source, degrees, 260, 210);
            let _ = TiltedImage::rotated(&shadow, degrees, 320, 260);
        }
        for elapsed in (0..=400).step_by(16) {
            let _ =
                BoardView::motion_overlay(&flight_motion, elapsed, &layout, 1.0, &cache, &renderer);
            let _ =
                BoardView::motion_overlay(&tap_motion, elapsed, &layout, 1.0, &cache, &renderer);
        }
        let mut area = testing::player_area_for_preview(&tap_after_view.players[0]);
        area.has_priority = true;
        area.pulse_elapsed_ms = 800;
        for run in 1..=2 {
            measure("flight+slide", run, || {
                let _ =
                    BoardView::motion_overlay(&flight_motion, 120, &layout, 1.0, &cache, &renderer);
            });
            measure("tap", run, || {
                let _ = BoardView::motion_overlay(&tap_motion, 80, &layout, 1.0, &cache, &renderer);
                if let Some(tap) = tap_motion.taps.first() {
                    let degrees =
                        i32::try_from(TiltedImage::whole_number(BoardMotion::angle_at(tap, 80)))
                            .unwrap_or(i32::MAX);
                    let _ = TiltedImage::rotated(&plain_source, degrees, 260, 210);
                    let _ = TiltedImage::rotated(&shadow, degrees, 320, 260);
                }
            });
        }
    }

    #[test]
    fn test_usage() {
        let view = BoardView::from(EngineHost::new_two_player());
        assert_eq!(view.view.turn_number, 1);
        assert_eq!(view.view.players.len(), 2);
        assert!(view.view.players.iter().all(|player| player.life == 20));
        assert_eq!(view.toast, None);
        assert!(!view.is_about_open);
        assert!(view.about_focus.is_none());
        assert!(!view.is_first_run_open);
        assert_eq!(view.first_run_download, settings::DownloadMode::AsIPlay);
    }
}

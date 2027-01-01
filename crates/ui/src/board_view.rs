use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, Context, FocusHandle, IntoElement, ParentElement, Render, Styled, Window};
use verdigris_rule_engine::turns;

use crate::cards;
use crate::layout;
use crate::online;
use crate::views::{self, CardClickResolver, CardClickTarget};
use crate::{
    BoardLayout, BoardMotion, CardView, FlightMotion, LIST_LINE_HEIGHT, LifeMotion, MotionClock,
    PORTRAIT_LIST_LINE_HEIGHT, PileMember, PlacedCard, PlayerView, SlideMotion, TapMotion, View,
    ZoneKind, constants, settings,
};
use verdigris_server::{EngineHost, GameFormat, MagicMatch, MoveKind};

pub struct BoardView {
    pub game: MagicMatch,
    pub view: View,
    pub motion: BoardMotion,
    pub clock: MotionClock,
    pub motion_layout: BoardLayout,
    pub last_layout: BoardLayout,
    pub last_places: Vec<PlacedCard>,
    pub toast: Option<String>,
    pub hovered: Option<u64>,
    pub selected_moves: Vec<u32>,
    pub damage_amounts: Vec<(u32, u32)>,
    pub card_menu: Option<u64>,
    pub pending_blocker: Option<u64>,
    pub concede_until_us: Option<u64>,
    pub pressed_card: Option<u64>,
    pub press_started_us: Option<u64>,
    pub last_press: Option<(u64, u64)>,
    pub is_about_open: bool,
    pub about_focus: Option<FocusHandle>,
    pub is_first_run_open: bool,
    pub first_run_download: settings::DownloadMode,
    pub drive_seat_one: bool,
    pub source_kind: views::SourceKind,
    pub online_toast_serial: u64,
    pub online_view_revision: Option<u64>,
}

impl BoardView {
    #[must_use]
    pub fn local_game() -> Self {
        let seed = Self::clock_seed();
        let decks = MagicMatch::ready_deck_names(GameFormat::OneVsOne);
        let mut board = Self::from(
            MagicMatch::new(GameFormat::OneVsOne, &decks, seed)
                .unwrap_or_else(|_| MagicMatch::from_engine_host(EngineHost::new_two_player(), 0)),
        );
        board.drive_seat_one = true;
        board.refresh_from_source();
        board
    }

    #[must_use]
    pub fn online_board() -> Self {
        let mut board = Self::from(MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        board.source_kind = views::SourceKind::Online;
        board
    }
}

impl From<MagicMatch> for BoardView {
    fn from(game: MagicMatch) -> Self {
        let mut game = game;
        let view = game.view(0);
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let last_places = BoardMotion::placements(&view, &layout);
        let mut board = Self {
            game,
            view,
            motion: BoardMotion::default(),
            clock: MotionClock::default(),
            motion_layout: layout.clone(),
            last_layout: layout,
            last_places,
            toast: None,
            hovered: None,
            selected_moves: Vec::new(),
            damage_amounts: Vec::new(),
            card_menu: None,
            pending_blocker: None,
            concede_until_us: None,
            pressed_card: None,
            press_started_us: None,
            last_press: None,
            is_about_open: false,
            about_focus: None,
            is_first_run_open: false,
            drive_seat_one: false,
            source_kind: views::SourceKind::Local,
            online_toast_serial: 0,
            online_view_revision: None,
            first_run_download: settings::DownloadMode::default(),
        };
        board.init_damage_amounts();
        board
    }
}

#[atomic_delegates]
impl Render for BoardView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

impl BoardView {
    #[must_use]
    pub fn clock_seed() -> u64 {
        #[cfg(target_family = "wasm")]
        {
            u64::try_from(web_time::Instant::now().elapsed().as_nanos()).unwrap_or(0)
        }
        #[cfg(not(target_family = "wasm"))]
        {
            u64::try_from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |duration| duration.as_nanos()),
            )
            .unwrap_or(u64::MAX)
        }
    }
}

impl BoardView {
    pub fn pass_priority(&mut self, cx: &mut Context<Self>) {
        if let Some(pass) = self
            .view
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .map(|candidate| candidate.number)
            && let Err(text) = self.take_moves(&[pass], &[])
        {
            self.toast = Some(text);
        }
        cx.notify();
    }

    pub fn attack_all(&mut self, cx: &mut Context<Self>) {
        self.selected_moves = self
            .view
            .moves
            .iter()
            .filter(|candidate| candidate.kind == MoveKind::Attacker)
            .map(|candidate| candidate.number)
            .collect();
        if let Err(text) = self.confirm_selection() {
            self.toast = Some(text);
        }
        cx.notify();
    }

    pub fn toggle_selected(&mut self, number: u32) {
        if let Some(position) =
            self.selected_moves.iter().position(|candidate| *candidate == number)
        {
            self.selected_moves.remove(position);
        } else {
            self.selected_moves.push(number);
        }
    }

    #[must_use]
    pub fn was_long_press(&mut self, card: u64) -> bool {
        if let Some((pressed, started)) = self.last_press
            && pressed == card
            && self.now_us().saturating_sub(started) >= constants::LONG_PRESS_US
        {
            self.last_press = None;
            return true;
        }
        false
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
    pub fn start_online_notify(&mut self, cx: &Context<Self>) {}
    pub fn click_card(&mut self, target: &CardClickTarget, cx: &mut Context<Self>) {}
    pub fn activate_clickable(
        &mut self,
        clickable: &views::Clickable,
        layout: &BoardLayout,
    ) -> Result<(), String> {
    }
    pub fn new_game(&mut self, cx: &mut Context<Self>) {}
    pub fn refresh_from_source(&mut self) {}
    pub fn sync_from_online(&mut self) {}
    pub fn publish_online_elements(&self, clickables: &[views::Clickable]) {}
    pub fn damage_left(&self) -> u32 {}
    pub fn damage_adjust(&mut self, number: u32, delta: i32) {}
    pub fn confirm_selection(&mut self) -> Result<(), String> {}
    pub fn next_step(&mut self, cx: &mut Context<BoardView>) {}
    pub fn confirm_primary(&mut self, cx: &mut Context<BoardView>) {}
    pub fn new_game_from_source(&mut self) {}
    pub fn click_by_name(&mut self, name: &str) -> Result<(), String> {}
    pub fn take_moves(&mut self, moves: &[u32], amounts: &[u32]) -> Result<(), String> {}
    pub fn press_card(&mut self, target: &views::PressTarget) {}
    pub fn damage_amount(&self, number: u32) -> u32 {}
    pub fn init_damage_amounts(&mut self) {}
    pub fn advance_motion(&mut self, next: &View) {}
}

#[rustfmt::skip]
impl BoardView {
    pub fn concede_armed(&mut self) -> bool { self.concede_until_us.is_some_and(|deadline| self.now_us() <= deadline) }
    #[must_use] pub fn is_online(&self) -> bool { self.source_kind == views::SourceKind::Online }
    #[must_use] pub fn online_spacer(height: f32) -> gpui::AnyElement { gpui::div().w_full().h(gpui::px(height)).into_any_element() }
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
    #[must_use]
    pub(crate) fn clickables(
        board: &View,
        layout: &BoardLayout,
        menu_card: Option<u64>,
        selected_moves: &[u32],
        concede_armed: bool,
        amounts: &[(u32, u32)],
    ) -> Vec<views::Clickable> {
    }
    #[must_use]
    pub(crate) fn annotated_view(&self) -> View {}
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
        on_press: &views::PressResolver,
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
        on_confirm: views::ClickHandler,
    ) -> views::ActionBar {
    }
    #[must_use]
    pub(crate) fn primary_label(
        board: &View,
        selected_moves: &[u32],
        amounts: &[(u32, u32)],
    ) -> (String, bool) {
    }
    pub(crate) fn stack_overlay(
        board: &View,
        layout: &BoardLayout,
        on_stack_click: &views::StackResolver,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn question_pill(
        board: &View,
        layout: &BoardLayout,
        selected_count: usize,
        damage_left: Option<u32>,
    ) -> Option<gpui::AnyElement> {
    }
    pub(crate) fn mana_pill(player: &PlayerView, layout: &BoardLayout) -> Option<gpui::AnyElement> {
    }
    pub(crate) fn command_overlay(
        board: &View,
        layout: &BoardLayout,
        on_card_click: &views::CardClickResolver,
        on_hover: &views::HoverResolver,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn list_overlays(
        board: &View,
        layout: &BoardLayout,
        clickables: &[views::Clickable],
        selected_moves: &[u32],
        on_line: &views::MoveResolver,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn damage_overlay(
        board: &View,
        layout: &BoardLayout,
        clickables: &[views::Clickable],
        amounts: &[(u32, u32)],
        on_adjust: &views::DamageResolver,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn blocker_lines(
        board: &View,
        layout: &BoardLayout,
        clickables: &[views::Clickable],
        selected_moves: &[u32],
    ) -> Vec<gpui::AnyElement> {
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
    pub(crate) fn online_is_empty_table(&self) -> bool {}
    pub(crate) fn online_empty_root(
        layout: &BoardLayout,
        width: f32,
        height: f32,
        escape: views::KeyDownHandler,
    ) -> gpui::Div {
    }
    pub(crate) fn online_snapshot() -> views::OnlineSnapshot {}
    pub(crate) fn online_overlay(width: f32, height: f32) -> Option<gpui::AnyElement> {}
    pub(crate) fn online_start_panel(
        snapshot: &views::OnlineSnapshot,
        width: f32,
        height: f32,
    ) -> (gpui::AnyElement, Vec<online::PageElement>) {
    }
    pub(crate) fn online_waiting_panel(
        snapshot: &views::OnlineSnapshot,
        width: f32,
        height: f32,
    ) -> (gpui::AnyElement, Vec<online::PageElement>) {
    }
    pub(crate) fn online_closed_panel(
        snapshot: &views::OnlineSnapshot,
        width: f32,
        height: f32,
    ) -> (gpui::AnyElement, Vec<online::PageElement>) {
    }
    pub(crate) fn online_panel(rect: layout::Rect) -> gpui::Div {}
    pub(crate) fn online_primary_button(label: &str) -> gpui::AnyElement {}
    pub(crate) fn online_quiet_button(label: &str, width: f32, height: f32) -> gpui::AnyElement {}
    pub(crate) fn online_element(
        name: &str,
        action: &str,
        rect: layout::Rect,
        index: Option<u32>,
        code: Option<String>,
        data_name: Option<String>,
    ) -> online::PageElement {
    }
    pub(crate) fn online_heading(text: &str) -> gpui::AnyElement {}
    pub(crate) fn online_label(text: &str) -> gpui::AnyElement {}
    pub(crate) fn online_tile(
        label_text: &str,
        sub: &str,
        selected: bool,
        symbols: &[String],
        width: f32,
        height: f32,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn online_start_layout(
        snapshot: &views::OnlineSnapshot,
        width: f32,
        height: f32,
    ) -> views::OnlineStartLayout {
    }
    pub(crate) fn online_tile_x(layout: &views::OnlineStartLayout, index: usize) -> f32 {}
    pub(crate) fn online_start_elements(
        snapshot: &views::OnlineSnapshot,
        layout: &views::OnlineStartLayout,
    ) -> Vec<online::PageElement> {
    }
    pub(crate) fn online_new_game_panel(
        snapshot: &views::OnlineSnapshot,
        layout: &views::OnlineStartLayout,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn online_games_panel(
        snapshot: &views::OnlineSnapshot,
        layout: &views::OnlineStartLayout,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn online_waiting_layout(width: f32, height: f32) -> views::OnlineWaitingLayout {}
    pub(crate) fn online_centred(
        text: &str,
        height: f32,
        size: f32,
        colour: gpui::Hsla,
        alegreya: bool,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn online_waiting_div(
        snapshot: &views::OnlineSnapshot,
        layout: &views::OnlineWaitingLayout,
    ) -> gpui::AnyElement {
    }
    pub(crate) fn online_pill(text: &str, width: f32, x: f32, y: f32) -> gpui::AnyElement {}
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

    pub(crate) fn win_text(board: &View, is_online: bool) -> Option<String> {}
    pub(crate) fn win_overlay(board: &View, is_online: bool) -> Option<gpui::AnyElement> {}
    pub(crate) fn about_handlers(cx: &Context<Self>) -> views::AboutHandlers {}
    pub(crate) fn info_button(on_click: views::ClickHandler, layout: &BoardLayout) -> AnyElement {}
    pub(crate) fn concede_button(
        on_click: views::ClickHandler,
        layout: &BoardLayout,
        armed: bool,
    ) -> AnyElement {
    }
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
    pub(crate) fn first_move_for_card(board: &View, card: u64) -> Option<u32> {}
    pub(crate) fn hand_items(board: &View, layout: &BoardLayout) -> Vec<views::Clickable> {}
    pub(crate) fn battlefield_items(
        board: &View,
        layout: &BoardLayout,
        selected_moves: &[u32],
    ) -> Vec<views::Clickable> {
    }
    pub(crate) fn stack_items(board: &View, layout: &BoardLayout) -> Vec<views::Clickable> {}
    pub(crate) fn portrait_items(board: &View, layout: &BoardLayout) -> Vec<views::Clickable> {}
    pub(crate) fn button_items(
        board: &View,
        layout: &BoardLayout,
        selected_moves: &[u32],
        concede_armed: bool,
        amounts: &[(u32, u32)],
    ) -> Vec<views::Clickable> {
    }
    pub(crate) fn menu_items(
        board: &View,
        layout: &BoardLayout,
        menu_card: Option<u64>,
        items: &[views::Clickable],
    ) -> Vec<views::Clickable> {
    }
    pub(crate) fn middle_items(
        board: &View,
        layout: &BoardLayout,
        drawn_cards: &[u64],
    ) -> Vec<views::Clickable> {
    }
    pub(crate) fn damage_items(
        board: &View,
        layout: &BoardLayout,
        items: &[views::Clickable],
    ) -> Vec<views::Clickable> {
    }
    pub(crate) fn lifted_cards(board: &View, selected_moves: &[u32]) -> Vec<u64> {}
    pub(crate) fn battlefield_rects(
        board: &View,
        layout: &BoardLayout,
        player: &PlayerView,
        is_opponent: bool,
        lifted: &[u64],
    ) -> Vec<(CardView, layout::Rect)> {
    }
    #[must_use]
    pub(crate) fn stack_item_rect(layout: &BoardLayout, index: usize) -> layout::Rect {}
    #[must_use]
    pub(crate) fn concede_rect(layout: &BoardLayout) -> layout::Rect {}
    pub(crate) fn card_menu_rects(
        layout: &BoardLayout,
        card_rect: layout::Rect,
        texts: &[String],
    ) -> Vec<layout::Rect> {
    }
    pub(crate) fn middle_list_rects(layout: &BoardLayout, texts: &[String]) -> Vec<layout::Rect> {}
    pub(crate) fn needed_list_width(layout: &BoardLayout, texts: &[String]) -> f32 {}
    pub(crate) fn list_wrapped_lines(layout: &BoardLayout, text: &str, width: f32) -> usize {}
    pub(crate) fn damage_receiver_rect(
        board: &View,
        layout: &BoardLayout,
        candidate: &verdigris_server::NumberedMove,
        items: &[views::Clickable],
    ) -> Option<layout::Rect> {
    }
    pub(crate) fn damage_receiver_name(
        board: &View,
        candidate: &verdigris_server::NumberedMove,
    ) -> String {
    }
    pub(crate) fn damage_stepper_rect(
        layout: &BoardLayout,
        receiver: layout::Rect,
        is_player: bool,
    ) -> layout::Rect {
    }
    pub(crate) fn activate_move_number(&mut self, number: u32) -> Result<(), String> {}
    pub(crate) fn activate_card_by_id(&mut self, card: u64) -> Result<(), String> {}
    pub(crate) fn activate_blocker_click(
        &mut self,
        card: u64,
        blocker_moves: &[verdigris_server::NumberedMove],
    ) {
    }
    pub(crate) fn number_of_kind(&self, kind: &MoveKind) -> Option<u32> {}
    pub(crate) fn activate_button_click(
        &mut self,
        clickable: &views::Clickable,
    ) -> Result<(), String> {
    }
    pub(crate) fn annotate_card(
        card: &mut CardView,
        id: u64,
        question_open: bool,
        playable: &[u64],
        candidates: &[u64],
        selected: &[u64],
        lifted: &[u64],
    ) {
    }
    pub(crate) fn stack_label(layout: &BoardLayout, first: layout::Rect) -> AnyElement {}
    pub(crate) fn target_names(
        board: &View,
        item: &verdigris_server::StackItemView,
    ) -> Vec<String> {
    }
    pub(crate) fn art_colours(name: &str) -> (u32, u32) {}
    pub(crate) fn panel_contains(group: &[&views::Clickable], line: &views::Clickable) -> bool {}
    pub(crate) fn list_title(board: &View, first: &views::Clickable) -> Option<String> {}
    pub(crate) fn list_panel(
        board: &View,
        layout: &BoardLayout,
        group: &[&views::Clickable],
        selected_moves: &[u32],
        on_line: &views::MoveResolver,
    ) -> AnyElement {
    }
    pub(crate) fn card_handlers(
        cx: &Context<BoardView>,
    ) -> (
        CardClickResolver,
        views::HoverResolver,
        views::PressResolver,
    ) {
    }
    pub(crate) fn button_handlers(
        cx: &Context<BoardView>,
    ) -> (
        views::ClickHandler,
        views::ClickHandler,
        views::ClickHandler,
        views::ClickHandler,
        views::ClickHandler,
    ) {
    }
    pub(crate) fn board_overlays(
        &self,
        annotated: &View,
        layout: &BoardLayout,
        clickables: &[views::Clickable],
        on_stack: &views::StackResolver,
        on_move: &views::MoveResolver,
        on_damage: &views::DamageResolver,
        damage_left: Option<u32>,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn move_handlers(
        cx: &Context<BoardView>,
    ) -> (
        views::ClickHandler,
        views::MoveResolver,
        views::DamageResolver,
        views::StackResolver,
    ) {
    }
    pub(crate) fn portrait_click_targets(
        &self,
        layout: &BoardLayout,
        cx: &Context<BoardView>,
    ) -> Vec<gpui::AnyElement> {
    }
    pub(crate) fn board_stack_matches(
        board: &View,
        clickable: &views::Clickable,
        stack_id: u64,
    ) -> bool {
    }
    pub(crate) fn end_overlays(
        &mut self,
        layout: &BoardLayout,
        window: &Window,
        cx: &Context<Self>,
        about: &views::AboutHandlers,
        first_run: &views::FirstRunHandlers,
    ) -> Vec<AnyElement> {
    }
    pub(crate) fn stack_item_element(
        board: &View,
        layout: &BoardLayout,
        item: &verdigris_server::StackItemView,
        index: usize,
        on_stack_click: &views::StackResolver,
    ) -> AnyElement {
    }
    pub(crate) fn finish_first_run(&self, mode: settings::DownloadMode, cx: &mut Context<Self>) {}
}

impl BoardView {
    pub(crate) fn list_line_height(layout: &BoardLayout) -> f32 {
        match layout.orientation {
            layout::Orientation::Landscape => LIST_LINE_HEIGHT * layout.scale,
            layout::Orientation::Portrait => PORTRAIT_LIST_LINE_HEIGHT * layout.scale,
        }
    }
}

#[rustfmt::skip]
impl BoardView {
    pub(crate) fn choice_label(board: &View) -> Option<String> { board.question.as_ref().map(|question| question.text.clone()) }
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
        BoardLayout, BoardMotion, BoardView, CardView, EngineHost, MagicMatch, MoveKind, View,
        settings,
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
                let engine = testing::engine_for_preview(state);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                        hovered,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
    fn online_screens_png_preview() {
        let config = testing::preview_config(1280, 800);
        let scene =
            testing::preview_scene("online_screens", Kind::App, testing::online_screen_states());
        scene.run(&config).expect("online screens PNG previews at 1280x800");
    }

    #[test]
    fn online_screens_portrait_png_preview() {
        let config = testing::preview_config(390, 844);
        let scene = testing::preview_scene(
            "online_screens_portrait",
            Kind::App,
            testing::online_screen_states(),
        );
        scene.run(&config).expect("online screens PNG previews at 390x844");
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
                let engine = testing::engine_for_preview(state);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(state);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
                    })
                    .into();
                view.into_any_element()
            }),
        }])
        .chain([PreviewElement {
            label: "pending discard".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let engine = testing::engine_for_preview(PreviewBoardState::PendingDiscard);
                let view: gpui::AnyView = cx
                    .new(|_| {
                        let mut created = BoardView::from(
                            verdigris_server::MagicMatch::from_engine_host(engine, 0),
                        );
                        created.toast = Some("That spell needs black mana.".to_owned());
                        created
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
                let engine = testing::engine_for_preview(PreviewBoardState::PlayableBoard);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(state);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                        hovered,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(state);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                let engine = testing::engine_for_preview(PreviewBoardState::BusyBoard);
                let view: gpui::AnyView = cx
                    .new(|_| BoardView {
                        toast: None,
                        ..BoardView::from(verdigris_server::MagicMatch::from_engine_host(engine, 0))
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
                    let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
                        testing::motion_destroy_engine(),
                        0,
                    ));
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
                    let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
                        testing::motion_draw_engine(),
                        0,
                    ));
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
                    let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
                        testing::motion_life_engine(),
                        0,
                    ));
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
                    let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
                        testing::motion_land_engine(),
                        0,
                    ));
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
        let mut view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(host, 0));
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

        use crate::cards::CardImageCache;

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
        for elapsed in (0..=400).step_by(16) {
            let _ =
                BoardView::motion_overlay(&flight_motion, elapsed, &layout, 1.0, &cache, &renderer);
        }
        for run in 1..=2 {
            measure("flight+slide", run, || {
                let _ =
                    BoardView::motion_overlay(&flight_motion, 120, &layout, 1.0, &cache, &renderer);
            });
        }
    }

    #[test]
    fn tap_motion_frame_timing() {
        use std::sync::Arc;
        use std::time::Instant;

        use gpui::SvgRenderer;
        use mirrorworks::Shape;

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
        let mut tap_host = testing::engine_for_preview(PreviewBoardState::BusyBoard);
        let tap_before = tap_host.snapshot(0);
        let forest = tap_before.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Forest" && !card.is_tapped())
            .expect("a forest")
            .clone();
        let action = verdigris_rule_engine::actions::Action::ActivateManaAbility {
            source: forest.entity,
            produces: verdigris_rule_engine::cards::ManaType::from(
                verdigris_rule_engine::cards::Color::Green,
            ),
        };
        let _ = tap_host.submit(tap_host.players[0], action);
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
        let shadow = TiltedImage::shadow_source(&plain_source, 110.0, 0).expect("shadow");
        for degrees in 0..=12 {
            let _ = TiltedImage::rotated(&plain_source, degrees, 260, 210);
            let _ = TiltedImage::rotated(&shadow, degrees, 320, 260);
        }
        for elapsed in (0..=400).step_by(16) {
            let _ =
                BoardView::motion_overlay(&tap_motion, elapsed, &layout, 1.0, &cache, &renderer);
        }
        let mut area = testing::player_area_for_preview(&tap_after_view.players[0]);
        area.has_priority = true;
        area.pulse_elapsed_ms = 800;
        for run in 1..=2 {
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
    fn board_view_moves_png_preview() {
        type Builder = fn() -> BoardView;
        let config = testing::preview_config(1280, 800);
        let builders: [(Builder, &str); 6] = [
            (testing::target_question_board, "target question"),
            (testing::stack_board, "stack with two items"),
            (testing::blockers_board, "blockers with lines"),
            (testing::damage_board, "divided damage"),
            (testing::card_list_board, "list on a card"),
            (testing::mode_list_board, "mode list"),
        ];
        let elements: Vec<PreviewElement> = builders
            .into_iter()
            .map(|(build, label)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |cx: &mut App| {
                    let view: gpui::AnyView = cx.new(|_| build()).into();
                    view.into_any_element()
                }),
            })
            .collect();
        let scene = testing::preview_scene("board_view_moves", Kind::App, elements);
        scene.run(&config).expect("board moves PNG previews");
    }

    #[test]
    fn board_view_moves_portrait_png_preview() {
        type Builder = fn() -> BoardView;
        let config = testing::preview_config(390, 844);
        let builders: [(Builder, &str); 7] = [
            (testing::target_question_board, "target question"),
            (testing::stack_board, "stack with two items"),
            (testing::blockers_board, "blockers with lines"),
            (testing::damage_board, "divided damage"),
            (testing::card_list_board, "list on a card"),
            (testing::mode_list_board, "mode list"),
            (testing::attackers_board, "two attackers marked"),
        ];
        let elements: Vec<PreviewElement> = builders
            .into_iter()
            .map(|(build, label)| PreviewElement {
                label: label.to_owned(),
                build: Box::new(move |cx: &mut App| {
                    let view: gpui::AnyView = cx.new(|_| build()).into();
                    view.into_any_element()
                }),
            })
            .collect();
        let scene = testing::preview_scene("board_view_moves_portrait", Kind::App, elements);
        scene.run(&config).expect("board moves portrait PNG previews");
    }

    #[test]
    fn when_seat_1_begins_seat_0_gets_a_turn_and_plays_a_land_by_clicking() {
        use verdigris_server::{GameFormat, MagicMatch, MoveKind};

        let decks = MagicMatch::ready_deck_names(GameFormat::OneVsOne);
        let mut found: Option<(BoardView, String)> = None;
        for seed in 0..60_u64 {
            let mut board = BoardView::from(
                MagicMatch::new(GameFormat::OneVsOne, &decks, seed).expect("a ready game"),
            );
            board.drive_seat_one = true;
            board.refresh_from_source();
            for _ in 0..10 {
                if board.view.turn_number == 2
                    && board.view.moves.iter().any(|candidate| candidate.kind == MoveKind::Play)
                {
                    break;
                }
                if board.click_by_name("Pass").is_err() {
                    break;
                }
            }
            if board.view.turn_number != 2 {
                continue;
            }
            let Some(play) =
                board.view.moves.iter().find(|candidate| candidate.kind == MoveKind::Play)
            else {
                continue;
            };
            let card_id = play.card.expect("a land move names its card");
            let land_name = board.view.players[0]
                .hand
                .iter()
                .find(|card| card.id == card_id)
                .map_or_else(String::new, |card| card.name().to_owned());
            if land_name.is_empty() {
                continue;
            }
            found = Some((board, land_name));
            break;
        }
        let (mut board, land_name) =
            found.expect("a seed where seat 1 begins and seat 0 holds a land");
        assert_eq!(board.view.turn_number, 2, "seat 1 took the first turn");
        assert_eq!(
            board.view.priority_seat,
            Some(0),
            "seat 0 to act, not stuck on seat 1"
        );
        board.click_by_name(&land_name).expect("playing the land by clicking it");
        assert!(
            board.view.players[0].battlefield.iter().any(|card| card.name() == land_name),
            "{land_name} is on the battlefield"
        );
    }

    #[test]
    fn an_online_board_plays_a_land_through_the_connection() {
        use verdigris_rule_engine::testing::{FOREST, MOUNTAIN, MockGame, P1, P2};
        use verdigris_server::{ClientMessage, MagicMatch, ServerMessage};

        use crate::Session;

        Session::reset_global();
        let (engine, players) = MockGame::new([P1.battlefield([FOREST]).hand([MOUNTAIN]), P2]);
        let mut game = MagicMatch::from_engine_host(
            EngineHost {
                game: engine,
                players,
            },
            0,
        );
        let view = game.view(0);
        let revision = view.revision;
        Session::with_global(|session| {
            session.start("http://x.test/SECRET".to_owned(), None, None, 0);
            session.socket_opened(0);
            session.handle_server(
                ServerMessage::Joined {
                    code: "K7QF".to_owned(),
                    seat: 0,
                    token: "token-0".to_owned(),
                },
                0,
            );
            session.handle_server(ServerMessage::View(Box::new(view)), 10);
            let _ = session.take_outgoing();
        });
        let mut board = BoardView::online_board();
        board.sync_from_online();
        assert_eq!(board.view.revision, revision);
        board.click_by_name("Mountain").expect("playing the Mountain online");
        let sent = Session::with_global(Session::take_outgoing);
        assert!(
            matches!(sent, Some(ClientMessage::TakeMoves { revision: queued, .. }) if queued == revision),
            "the click queued a take for the server: {sent:?}"
        );
        Session::with_global(|session| {
            session.handle_server(
                ServerMessage::Refused {
                    text: "Not your move.".to_owned(),
                },
                20,
            );
        });
        board.sync_from_online();
        assert_eq!(board.toast.as_deref(), Some("Not your move."));
        let mut moved_on = game.view(0);
        moved_on.revision = revision.saturating_add(1);
        Session::with_global(|session| {
            session.handle_server(ServerMessage::View(Box::new(moved_on)), 30);
        });
        board.sync_from_online();
        assert_eq!(board.toast, None, "the message goes when the game moves on");
        Session::reset_global();
    }

    #[test]
    fn the_portrait_stack_sits_below_concede_and_the_middle_list_fits_the_screen() {
        let layout = BoardLayout::from_viewport(390.0, 844.0);
        let concede = BoardView::concede_rect(&layout);
        let stack = BoardView::stack_item_rect(&layout, 0);
        assert_eq!(stack.x, 16.0 * layout.scale, "the stack hugs the left edge");
        assert_eq!(
            stack.y,
            12.0f32.mul_add(layout.scale, concede.y + concede.height)
        );
        let line = BoardView::middle_list_rects(&layout, &["one".to_owned(), "two".to_owned()])[0];
        assert_eq!(
            line.width,
            390.0 - 32.0,
            "the middle list is the screen minus 32"
        );
        assert_eq!(line.x, 16.0, "centred with the same margin on both sides");
    }

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        assert_eq!(view.view.turn_number, 1);
        assert_eq!(view.view.players.len(), 2);
        assert!(view.view.players.iter().all(|player| player.life == 20));
        assert_eq!(view.toast, None);
        assert!(!view.is_about_open);
        assert!(view.about_focus.is_none());
        assert!(!view.is_first_run_open);
        assert_eq!(view.first_run_download, settings::DownloadMode::AsIPlay);
    }

    #[test]
    fn a_whole_game_played_by_clicking_the_board() {
        use verdigris_rule_engine::testing::{
            CHILD_OF_NIGHT, COLOSSAL_DREADMAW, FOREST, GIANT_SPIDER, GRIZZLY_BEARS, LIGHTNING_BOLT,
            MOUNTAIN, MockGame, P1, P2,
        };
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([
            P1.battlefield([FOREST, FOREST, COLOSSAL_DREADMAW]).hand([
                MOUNTAIN,
                LIGHTNING_BOLT,
                GRIZZLY_BEARS,
            ]),
            P2.battlefield([GIANT_SPIDER, GRIZZLY_BEARS, CHILD_OF_NIGHT]).life(6),
        ]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.game.set_auto_pass(1, true);
        board.click_by_name("Mountain").expect("playing the Mountain by clicking it");
        board.click_by_name("Lightning Bolt").expect("casting the Bolt by clicking it");
        let pending = format!("{:?}", board.game.host_mut().game.pending_choice());
        assert!(
            board.view.question.is_some(),
            "a target question follows the cast: pending {pending} stack {:?} priority {:?} moves {:?}",
            board.view.stack,
            board.view.priority_seat,
            board.view.moves
        );
        board.click_by_name("Child of Night").expect("choosing its target by clicking it");
        board.click_by_name("Pass").expect("passing with the Bolt on the stack");
        assert!(
            board.view.players[1].graveyard.iter().any(|card| card.name() == "Child of Night"),
            "the Bolt killed the Child of Night: {:?}",
            board.view.players[1].graveyard
        );
        board.click_by_name("Grizzly Bears").expect("casting the Bears by clicking them");
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        board.click_by_name("Colossal Dreadmaw").expect("marking the Dreadmaw as an attacker");
        assert_eq!(board.selected_moves.len(), 1, "one attacker is marked");
        board.click_by_name("Attack").expect("confirming the attackers");
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareBlockers && view.priority_seat == Some(1)
        });
        let theirs = board.game.view(1);
        let blockers: Vec<u32> = theirs
            .moves
            .iter()
            .filter(|candidate| candidate.text.contains("Block Colossal Dreadmaw with"))
            .map(|candidate| candidate.number)
            .collect();
        assert_eq!(
            blockers.len(),
            2,
            "both blockers are offered: {:?}",
            theirs.moves
        );
        board
            .game
            .take(1, theirs.revision, &blockers, &[])
            .expect("the opponent declares both blockers");
        board.refresh_from_source();
        testing::advance_board(&mut board, &|view| view.question.is_some());
        testing::divide_damage_by_clicks(&mut board, &[("Giant Spider", 4), ("Grizzly Bears", 2)]);
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        let theirs = &board.view.players[1];
        assert!(
            theirs.graveyard.iter().any(|card| card.name() == "Giant Spider")
                && theirs.graveyard.iter().any(|card| card.name() == "Grizzly Bears"),
            "both blockers died to the divided damage: {:?}",
            theirs.graveyard
        );
        assert!(
            board.view.players[0].battlefield.iter().any(|card| card.name() == "Grizzly Bears"),
            "the cast Bears are on the battlefield"
        );
    }

    #[test]
    fn blocking_by_clicking_own_creature_then_attacker() {
        use verdigris_rule_engine::testing::{
            COLOSSAL_DREADMAW, GIANT_SPIDER, GRIZZLY_BEARS, MockGame, P1, P2,
        };
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([
            P1.battlefield([GIANT_SPIDER, GRIZZLY_BEARS]),
            P2.battlefield([COLOSSAL_DREADMAW]),
        ]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareAttackers
                && view.priority_seat == Some(1)
                && view.active_seat == 1
        });
        let theirs = board.game.view(1);
        let attack = theirs
            .moves
            .iter()
            .find(|candidate| candidate.text == "Attack")
            .expect("the Dreadmaw can attack")
            .number;
        board.game.take(1, theirs.revision, &[attack], &[]).expect("the opponent attacks");
        board.refresh_from_source();
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareBlockers && view.priority_seat == Some(0)
        });
        board.click_by_name("Giant Spider").expect("clicking the first blocker");
        board.click_by_name("Colossal Dreadmaw").expect("clicking the attacker it blocks");
        board.click_by_name("Grizzly Bears").expect("clicking the second blocker");
        board.click_by_name("Colossal Dreadmaw").expect("clicking the attacker it blocks");
        assert_eq!(board.selected_moves.len(), 2, "two blocks are marked");
        board.click_by_name("Block").expect("confirming the blocks");
        for _ in 0..80 {
            let theirs = board.game.view(1);
            if theirs.question.is_some() {
                let find = |text: &str| {
                    theirs
                        .moves
                        .iter()
                        .find(|candidate| candidate.text.contains(text))
                        .unwrap_or_else(|| {
                            panic!("no move containing {text:?} in {:?}", theirs.moves)
                        })
                        .number
                };
                board
                    .game
                    .take(
                        1,
                        theirs.revision,
                        &[
                            find("damage to Giant Spider"),
                            find("damage to Grizzly Bears"),
                        ],
                        &[4, 2],
                    )
                    .expect("the opponent divides the damage");
                break;
            }
            if board.view.priority_seat == Some(0) {
                if board.click_by_name("Pass").is_err() {
                    let pass = board
                        .view
                        .moves
                        .iter()
                        .find(|candidate| candidate.kind == MoveKind::Pass)
                        .map(|candidate| candidate.number)
                        .expect("seat 0 can pass");
                    board.take_moves(&[pass], &[]).expect("passing is accepted");
                }
            } else if let Some(pass) = theirs
                .moves
                .iter()
                .find(|candidate| candidate.kind == MoveKind::Pass)
                .map(|candidate| candidate.number)
            {
                board.game.take(1, theirs.revision, &[pass], &[]).expect("passing is accepted");
            }
            board.refresh_from_source();
            if board.view.step == turns::Step::PostcombatMain {
                break;
            }
        }
        board.refresh_from_source();
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        let mine = &board.view.players[0];
        assert!(
            mine.graveyard.iter().any(|card| card.name() == "Giant Spider")
                && mine.graveyard.iter().any(|card| card.name() == "Grizzly Bears"),
            "both blockers died: {:?}",
            mine.graveyard
        );
    }

    #[test]
    fn choosing_a_player_target_by_clicking_the_portrait() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([
            P1.battlefield([MOUNTAIN]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.game.set_auto_pass(1, true);
        board.click_by_name("Lightning Bolt").expect("casting the Bolt");
        board.click_by_name("Opponent").expect("choosing the opponent as the target");
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        assert_eq!(
            board.view.players[1].life, 17,
            "the Bolt dealt 3 to the opponent"
        );
    }

    #[test]
    fn choosing_both_modes_from_the_middle_list_then_their_targets() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{BARBED_LIGHTNING, GRIZZLY_BEARS, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([
            P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R, 2]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.game.set_auto_pass(1, true);
        board.click_by_name("Barbed Lightning").expect("casting Barbed Lightning");
        assert!(
            board.view.question.is_some(),
            "a modes question follows the cast: {:?} moves {:?} toast {:?}",
            board.view.question,
            board.view.moves,
            board.toast
        );
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let mode_lines: Vec<String> = board
            .view
            .moves
            .iter()
            .filter(|candidate| candidate.text.starts_with("Barbed Lightning deals"))
            .map(|candidate| candidate.text.clone())
            .collect();
        assert_eq!(
            mode_lines.len(),
            2,
            "both modes are offered: {mode_lines:?}"
        );
        let width = BoardView::needed_list_width(&layout, &mode_lines);
        assert!(
            width > 290.0 && width <= 560.0,
            "the mode list is as wide as its longest line needs, at most 560: {width}"
        );
        let rects = BoardView::clickables(&board.view, &layout, None, &[], false, &[]);
        let mode_rects: Vec<&views::Clickable> =
            rects.iter().filter(|item| mode_lines.contains(&item.name)).collect();
        assert_eq!(mode_rects.len(), 2, "both mode lines are clickable");
        for rect in &mode_rects {
            assert_eq!(rect.rect.width, width, "the list is as wide as needed");
            assert!(
                rect.rect.x + rect.rect.width <= 1280.0,
                "the list stays on the 1280 screen: {:?}",
                rect.rect
            );
            assert_eq!(
                rect.rect.height,
                BoardView::list_line_height(&layout)
                    * f32::from(
                        u16::try_from(BoardView::list_wrapped_lines(&layout, &rect.name, width,))
                            .unwrap_or(u16::MAX)
                    ),
                "a wrapped line grows: {}",
                rect.name
            );
        }
        let very_long = vec!["word ".repeat(40)];
        assert_eq!(
            BoardView::needed_list_width(&layout, &very_long),
            560.0,
            "a longer line is capped and wraps"
        );
        assert!(
            BoardView::list_wrapped_lines(&layout, &very_long[0], 560.0) > 1,
            "the capped line grows to two or more lines"
        );
        board
            .click_by_name("Barbed Lightning deals 3 damage to target creature")
            .expect("marking the first mode");
        board
            .click_by_name("Barbed Lightning deals 3 damage to target player or planeswalker")
            .expect("marking the second mode");
        assert_eq!(board.selected_moves.len(), 2, "both modes are marked");
        board.click_by_name("Done").expect("confirming the modes");
        board.click_by_name("Grizzly Bears").expect("choosing the creature for the first mode");
        board.click_by_name("Opponent").expect("choosing the player for the second mode");
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        assert_eq!(board.view.players[1].life, 17);
        assert!(
            board.view.players[1].graveyard.iter().any(|card| card.name() == "Grizzly Bears"),
            "the first mode killed the Bears"
        );
    }

    #[test]
    fn choosing_a_number_from_the_middle_list() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{JACKED_RABBIT, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([P1.hand([JACKED_RABBIT]).mana_pool(mana![6, W]), P2]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.game.set_auto_pass(1, true);
        board.click_by_name("Jacked Rabbit").expect("casting the Rabbit");
        assert!(
            board.view.question.is_some(),
            "a number question follows the cast: {:?} moves {:?} toast {:?}",
            board.view.question,
            board.view.moves,
            board.toast
        );
        board.click_by_name("Choose 5 for Jacked Rabbit").expect("choosing five");
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        let rabbit = board.view.players[0]
            .battlefield
            .iter()
            .find(|card| card.name() == "Jacked Rabbit")
            .expect("the Rabbit entered");
        assert!(
            rabbit.counters.iter().any(|counter| counter.label == "+1/+1" && counter.amount == 5),
            "X=5 enters with five counters: {:?}",
            rabbit.counters
        );
    }

    #[test]
    fn countering_a_spell_by_clicking_it_on_the_stack() {
        use verdigris_rule_engine::mana;
        use verdigris_rule_engine::testing::{
            CANCEL, GRIZZLY_BEARS, LIGHTNING_BOLT, MOUNTAIN, MockGame, P1, P2,
        };
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([
            P1.battlefield([MOUNTAIN, MOUNTAIN])
                .hand([LIGHTNING_BOLT, CANCEL])
                .mana_pool(mana![R, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.game.set_auto_pass(1, true);
        board.click_by_name("Lightning Bolt").expect("casting the Bolt");
        board.click_by_name("Grizzly Bears").expect("targeting the Bears");
        assert_eq!(
            board.view.stack.len(),
            1,
            "the Bolt is on the stack: stack {:?} question {:?} moves {:?} toast {:?}",
            board.view.stack,
            board.view.question,
            board.view.moves,
            board.toast
        );
        let legal = board
            .game
            .host_mut()
            .game
            .read_rules(|_answers, legal| {
                legal
                    .actions
                    .iter()
                    .filter(|(action, legality)| {
                        matches!(action, verdigris_rule_engine::actions::Action::Cast { .. })
                            && *legality == verdigris_rule_engine::rules::Legality::Legal
                    })
                    .map(|(action, _)| format!("{action:?}"))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let snapshot = board.game.host_mut().snapshot(0);
        let cancel =
            snapshot.players[0].hand.iter().find(|card| card.name() == "Cancel").map(|card| {
                format!(
                    "cost_now {:?} mana_cost {:?}",
                    card.cost_now,
                    card.mana_cost()
                )
            });
        let pool = format!("{:?}", snapshot.players[0].mana_pool);
        assert!(
            board.view.moves.iter().any(|candidate| candidate.text == "Cast Cancel"),
            "Cancel is offered: legal casts {legal:?} cancel {cancel:?} pool {pool} stack {:?} moves {:?} toast {:?}",
            board.view.stack,
            board.view.moves,
            board.toast
        );
        board.click_by_name("Cancel").expect("casting Cancel in response");
        assert!(
            board.view.moves.iter().any(|candidate| candidate.target_stack.is_some()),
            "Cancel can target the Bolt on the stack: stack {:?} moves {:?} toast {:?}",
            board.view.stack,
            board.view.moves,
            board.toast
        );
        board.click_by_name("Lightning Bolt").expect("countering the Bolt on the stack");
        assert!(
            board.view.question.is_none() && board.view.stack.len() == 2,
            "Cancel is on the stack above the Bolt: stack {:?} question {:?} toast {:?}",
            board.view.stack,
            board.view.question,
            board.toast
        );
        testing::advance_board(&mut board, &|view| view.step == turns::Step::PostcombatMain);
        assert!(
            board.view.players[0].graveyard.iter().any(|card| card.name() == "Lightning Bolt"),
            "the countered Bolt is in the graveyard"
        );
        assert!(
            board.view.players[1].battlefield.iter().any(|card| card.name() == "Grizzly Bears"),
            "the Bears survived"
        );
    }

    #[test]
    fn discarding_two_cards_by_marking_them_then_done() {
        use verdigris_rule_engine::testing::{
            FOREST, GRIZZLY_BEARS, MOUNTAIN, MockGame, P1, P2, SWAMP,
        };

        let (mut game, players) = MockGame::new([
            P1.hand([
                FOREST,
                MOUNTAIN,
                SWAMP,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [first, second] = players;
        game.play([first.end_turn(), second.end_turn()]).expect("turn ends");
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        assert!(board.view.question.is_some(), "a discard question is open");
        board.click_by_name("Forest").expect("marking the Forest to discard");
        board.click_by_name("Mountain").expect("marking the Mountain to discard");
        assert_eq!(board.selected_moves.len(), 2, "two discards are marked");
        board.click_by_name("Done").expect("confirming the discards");
        let graveyard: Vec<&str> =
            board.view.players[0].graveyard.iter().map(verdigris_server::CardView::name).collect();
        assert!(
            graveyard.contains(&"Forest") && graveyard.contains(&"Mountain"),
            "both marked cards were discarded: {graveyard:?}"
        );
    }

    #[test]
    fn conceding_needs_two_clicks_within_three_seconds() {
        let host = EngineHost::new_two_player();
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.use_virtual_clock();
        board.click_by_name("Concede").expect("first concede click arms it");
        assert!(!board.view.is_game_over);
        for _ in 0..200 {
            board.tick_virtual_clock();
        }
        board.click_by_name("Concede").expect("after three seconds the button is Concede again");
        assert!(!board.view.is_game_over, "a late second click only re-arms");
        board.click_by_name("Really concede?").expect("the second click concedes");
        assert!(board.view.is_game_over);
        assert_eq!(board.view.winner_seat, Some(1));
    }

    #[test]
    fn attack_with_all_declares_every_attacker() {
        use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]), P2]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        board.click_by_name("Attack with all").expect("attacking with all");
        assert!(
            board.view.players[0].battlefield.iter().all(|card| card.attacking_seat == Some(1)),
            "both Bears declared as attackers: {:?}",
            board.view.players[0].battlefield
        );
    }

    #[test]
    fn the_small_list_beside_a_card_offers_its_moves() {
        use verdigris_rule_engine::testing::{FOREST, LLANOWAR_ELVES, MockGame, P1, P2};
        use verdigris_rule_engine::turns;

        let (game, players) = MockGame::new([P1.battlefield([LLANOWAR_ELVES, FOREST]), P2]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        testing::advance_board(&mut board, &|view| {
            view.step == turns::Step::DeclareAttackers && view.priority_seat == Some(0)
        });
        board.click_by_name("Llanowar Elves").expect("clicking the Elves");
        assert!(
            board.card_menu.is_some(),
            "the small list beside the Elves is open"
        );
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let armed = board.concede_armed();
        let items = BoardView::clickables(
            &board.view,
            &layout,
            board.card_menu,
            &board.selected_moves,
            armed,
            &board.damage_amounts,
        );
        assert!(items.iter().any(|item| item.name == "Tap for green"));
        assert!(items.iter().any(|item| item.name == "Attack"));
        board.click_by_name("Tap for green").expect("tapping the Elves from the list");
        assert_eq!(board.view.players[0].mana_pool.green, 1);
    }

    #[test]
    fn passing_until_something_happens_auto_passes_later_turns() {
        use verdigris_rule_engine::testing::{GRIZZLY_BEARS, MockGame, P1, P2};

        let (game, players) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let host = EngineHost { game, players };
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board
            .click_by_name("Pass until something happens")
            .expect("passing until something happens");
        assert_eq!(
            board.view.priority_seat,
            Some(1),
            "the pass reached the opponent"
        );
        let theirs = board.game.view(1);
        let pass = theirs
            .moves
            .iter()
            .find(|candidate| candidate.kind == MoveKind::Pass)
            .expect("the opponent can pass")
            .number;
        board.game.take(1, theirs.revision, &[pass], &[]).expect("the opponent passes");
        board.refresh_from_source();
        assert_eq!(
            board.view.priority_seat,
            Some(1),
            "seat 0 was auto-passed straight back to the opponent"
        );
    }

    #[test]
    fn a_long_press_inspects_instead_of_playing() {
        let host = EngineHost::new_two_player();
        let mut board = BoardView::from(MagicMatch::from_engine_host(host, 0));
        board.use_virtual_clock();
        let card = board.view.players[0].hand[0].id;
        let press = |board: &mut BoardView, down: bool| {
            board.press_card(&views::PressTarget { card, down });
        };
        press(&mut board, true);
        for _ in 0..5 {
            board.tick_virtual_clock();
        }
        press(&mut board, false);
        assert!(
            !board.was_long_press(card),
            "a quick press is a click, not an inspect"
        );
        press(&mut board, true);
        for _ in 0..40 {
            board.tick_virtual_clock();
        }
        press(&mut board, false);
        assert!(
            board.was_long_press(card),
            "half a second held is an inspect"
        );
    }
}

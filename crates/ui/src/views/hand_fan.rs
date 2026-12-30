use std::ops::Range;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{AnyElement, Context, IntoElement, Render, ScrollDelta, SvgRenderer, Window};

use crate::CardSnapshot;
use crate::cards;
use crate::views;

pub struct HandFan {
    pub cards: Vec<CardSnapshot>,
    pub offset: usize,
    pub player: Entity,
    pub on_card_click: Option<views::CardClickResolver>,
    pub hovered: Option<Entity>,
    pub on_hover: Option<views::HoverResolver>,
    pub entering: Vec<Entity>,
    pub visible_max: usize,
    pub fan_width: f32,
}

#[atomic_delegates]
impl Render for HandFan {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

#[atomic_delegates]
impl HandFan {
    pub fn stride(visible: usize, width: f32) -> f32 {}

    pub fn thumb_geometry(
        track_width: f32,
        offset: usize,
        total: usize,
        visible: usize,
    ) -> (f32, f32) {
    }

    pub fn scroll_step(delta: &ScrollDelta) -> isize {}

    pub fn fan_strip(
        &self,
        cx: &Context<Self>,
        scale_factor: f32,
        renderer: &SvgRenderer,
    ) -> AnyElement {
    }

    pub fn page_slider(&self, cx: &Context<Self>) -> AnyElement {}

    pub fn slider_track(&self, cx: &Context<Self>) -> AnyElement {}
}

#[rustfmt::skip]
impl HandFan {
    pub fn page_visible_count(&self, total: usize) -> usize { total.min(self.visible_max) }

    pub fn clamped_page_offset(&self, offset: usize, total: usize) -> usize {
        offset.min(total.saturating_sub(self.page_visible_count(total)))
    }
}

impl HandFan {
    pub fn page_range(&self, offset: usize, total: usize) -> Range<usize> {
        let start = self.clamped_page_offset(offset, total);
        start..start.saturating_add(self.page_visible_count(total))
    }

    pub fn retarget(&mut self, cards: Vec<CardSnapshot>) {
        self.entering = cards
            .iter()
            .filter(|card| !self.cards.iter().any(|old| old.entity == card.entity))
            .map(|card| card.entity)
            .collect();
        self.offset = self.clamped_page_offset(self.offset, cards.len());
        self.cards = cards;
    }

    pub fn scroll_by(&mut self, step: isize) {
        let total = self.cards.len();
        self.offset = self.clamped_page_offset(self.offset.saturating_add_signed(step), total);
    }
}

#[atomic_delegates]
impl HandFan {
    pub(crate) fn rise_at(slot: f32, visible: usize) -> f32 {}

    pub(crate) fn tilt_at(slot: f32, visible: usize) -> f32 {}

    pub(crate) fn fan_card_face(
        card: &CardSnapshot,
        slot: f32,
        spawn_from: f32,
        page_visible: usize,
        is_hovered: bool,
        scale: f32,
        on_click: Option<views::ClickHandler>,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: SvgRenderer,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn spread_for(fan_index: usize, hovered_slot: Option<usize>) -> f32 {}

    pub(crate) fn scaled_card_face(
        card: &CardSnapshot,
        scale: f32,
        on_click: Option<views::ClickHandler>,
        scale_factor: f32,
        renderer: &SvgRenderer,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn fan_card(
        &self,
        cx: &Context<Self>,
        card: &CardSnapshot,
        fan_index: usize,
        page_visible: usize,
        hovered_slot: Option<usize>,
        on_click: Option<views::ClickHandler>,
        scale_factor: f32,
        renderer: SvgRenderer,
    ) -> AnyElement {
    }
}

#[rustfmt::skip]
impl HandFan {
    pub(crate) fn scalar_count(count: usize) -> f32 {
        f32::from(u16::try_from(count).unwrap_or(u16::MAX))
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use bevy::prelude::Entity;
    use gpui::{App, AppContext as _, IntoElement as _};
    use lele_gpui_preview::scene::{GpuiScene, GpuiState, GpuiTimeline};
    use lele_preview_core::scene::Kind;
    use rstest::rstest;

    use crate::EngineHost;
    use crate::layout;
    use crate::testing;
    use crate::testing::PreviewElement;

    use super::HandFan;

    #[test]
    fn hand_fan_ui_png_preview() {
        let config = testing::preview_config(1280, 560);
        let small = testing::hand_fan_for_preview(3).cards;
        let large = testing::hand_fan_for_preview(15).cards;
        let closed_fan = PreviewElement {
            label: "3 cards in hand".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let fan = cx.new(|_| HandFan {
                    cards: small.clone(),
                    offset: 0,
                    player: Entity::PLACEHOLDER,
                    on_card_click: None,
                    on_hover: None,
                    hovered: None,
                    entering: Vec::new(),
                    visible_max: layout::LANDSCAPE_HAND_VISIBLE_MAX,
                    fan_width: layout::HAND_FAN_WIDTH,
                });
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let paged_fan = PreviewElement {
            label: "15 cards in hand".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let fan = cx.new(|_| HandFan {
                    cards: large.clone(),
                    offset: 5,
                    player: Entity::PLACEHOLDER,
                    on_card_click: None,
                    on_hover: None,
                    hovered: None,
                    entering: Vec::new(),
                    visible_max: layout::LANDSCAPE_HAND_VISIBLE_MAX,
                    fan_width: layout::HAND_FAN_WIDTH,
                });
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let hovered_fan = PreviewElement {
            label: "one card hovered".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut fan = testing::hand_fan_for_preview(7);
                fan.hovered = fan.cards.get(3).map(|card| card.entity);
                let view: gpui::AnyView = cx.new(|_| fan).into();
                view.into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            "hand_fan",
            Kind::Component,
            vec![closed_fan, paged_fan, hovered_fan],
        );
        scene.run(&config).expect("hand fan PNG previews");
    }

    #[rstest]
    #[case::count_1_png_preview(1)]
    #[case::count_2_png_preview(2)]
    #[case::count_3_png_preview(3)]
    #[case::count_5_png_preview(5)]
    #[case::count_7_png_preview(7)]
    #[case::count_10_png_preview(10)]
    #[case::count_15_png_preview(15)]
    #[case::count_30_png_preview(30)]
    #[case::count_60_png_preview(60)]
    fn hand_fan_card_counts_png_preview(#[case] count: usize) {
        let config = testing::preview_config(1280, 400);
        let labelled = PreviewElement {
            label: format!("{count} cards in hand"),
            build: Box::new(move |cx: &mut App| {
                let fan = cx.new(|_| testing::hand_fan_for_preview(count));
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            &format!("hand_fan_{count}"),
            Kind::Component,
            vec![labelled],
        );
        scene.run(&config).expect("hand fan count PNG preview");
    }

    #[test]
    fn test_usage() {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let cards = host.snapshot().players.first().expect("two players").hand.clone();
        let fan = HandFan {
            cards,
            offset: 0,
            player: Entity::from(player),
            on_card_click: None,
            on_hover: None,
            hovered: None,
            entering: Vec::new(),
            visible_max: layout::LANDSCAPE_HAND_VISIBLE_MAX,
            fan_width: layout::HAND_FAN_WIDTH,
        };
        assert_eq!(fan.cards.len(), 7);
        assert_eq!(fan.offset, 0);
        assert_eq!(fan.page_visible_count(fan.cards.len()), 7);
        assert_eq!(HandFan::scalar_count(7), 7.0);
    }

    #[test]
    fn hand_fan_ui_mp4_preview() {
        let config = testing::preview_config(1280, 400);
        testing::PreviewHandFan::reset_scroll();
        let scroll = GpuiScene {
            name: "hand_fan_scroll".to_owned(),
            kind: Kind::Component,
            build: testing::PreviewHandFan::root_build,
            states: vec![GpuiState {
                label: "scroll 30 cards".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "scroll 30 cards".to_owned(),
                frames: 24,
                fps: 30,
                apply: testing::PreviewHandFan::apply_scroll,
            }),
        };
        scroll.run(&config).expect("hand fan scroll MP4 preview");
        testing::PreviewHandFan::reset_draw();
        let draw = GpuiScene {
            name: "hand_fan_draw".to_owned(),
            kind: Kind::Component,
            build: testing::PreviewHandFan::root_build,
            states: vec![GpuiState {
                label: "draw a card".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "draw a card".to_owned(),
                frames: 30,
                fps: 30,
                apply: testing::PreviewHandFan::apply_draw,
            }),
        };
        draw.run(&config).expect("hand fan draw MP4 preview");
        testing::PreviewHandFan::reset_hover();
        testing::PreviewPointer::reset_fan_sweep();
        let hover = GpuiScene {
            name: "hand_fan_hover".to_owned(),
            kind: Kind::Component,
            build: testing::PreviewHandFan::root_build,
            states: vec![GpuiState {
                label: "hover sweep".to_owned(),
                apply: testing::PreviewHandFan::rest,
            }],
            timeline: Some(GpuiTimeline {
                label: "hover sweep".to_owned(),
                frames: 60,
                fps: 30,
                apply: testing::PreviewPointer::apply,
            }),
        };
        hover.run(&config).expect("hand fan hover MP4 preview");
    }

    #[test]
    fn retarget_marks_only_new_cards_as_entering() {
        let mut fan = testing::hand_fan_for_preview(6);
        assert_eq!(fan.entering.len(), 0);
        let drawn = testing::hand_fan_for_preview(7).cards;
        fan.retarget(drawn);
        assert_eq!(fan.cards.len(), 7);
        assert_eq!(fan.entering.len(), 1);
        assert_eq!(
            fan.entering.first(),
            fan.cards.last().map(|card| card.entity).as_ref()
        );
        let same = fan.cards.clone();
        fan.retarget(same);
        assert_eq!(fan.entering.len(), 0);
    }

    #[rstest]
    #[case(0, 0)]
    #[case(1, 1)]
    #[case(10, 10)]
    #[case(11, 10)]
    #[case(60, 10)]
    fn page_visible_count_caps_at_the_layout_limit(#[case] total: usize, #[case] expected: usize) {
        let fan = testing::hand_fan_for_preview(total);
        assert_eq!(fan.page_visible_count(total), expected);
    }

    #[rstest]
    #[case(7, 6)]
    #[case(6, 6)]
    #[case(3, 3)]
    #[case(0, 0)]
    fn page_visible_count_honours_the_layout_limit(#[case] total: usize, #[case] expected: usize) {
        let fan = testing::hand_fan_for_preview(0);
        let fan = HandFan {
            visible_max: layout::PORTRAIT_HAND_VISIBLE_MAX,
            ..fan
        };
        assert_eq!(fan.page_visible_count(total), expected);
    }

    #[rstest]
    #[case(0, 0, 0)]
    #[case(5, 7, 0)]
    #[case(0, 10, 0)]
    #[case(5, 10, 0)]
    #[case(0, 11, 0)]
    #[case(9, 11, 1)]
    #[case(0, 60, 0)]
    #[case(50, 60, 50)]
    #[case(99, 60, 50)]
    fn clamped_page_offset_stays_inside_the_page_window(
        #[case] offset: usize,
        #[case] total: usize,
        #[case] expected: usize,
    ) {
        let fan = testing::hand_fan_for_preview(total);
        assert_eq!(fan.clamped_page_offset(offset, total), expected);
    }

    #[rstest]
    #[case(0, 0, 0..0)]
    #[case(0, 7, 0..7)]
    #[case(0, 10, 0..10)]
    #[case(0, 11, 0..10)]
    #[case(5, 11, 1..11)]
    #[case(0, 60, 0..10)]
    #[case(45, 60, 45..55)]
    #[case(99, 60, 50..60)]
    fn page_range_covers_one_page(
        #[case] offset: usize,
        #[case] total: usize,
        #[case] expected: Range<usize>,
    ) {
        let fan = testing::hand_fan_for_preview(total);
        assert_eq!(fan.page_range(offset, total), expected);
    }

    #[rstest]
    #[case(0, -1, 7, 0)]
    #[case(0, 1, 7, 0)]
    #[case(0, 1, 11, 1)]
    #[case(5, 1, 11, 1)]
    #[case(3, -2, 11, 0)]
    #[case(0, 100, 60, 50)]
    #[case(50, -100, 60, 0)]
    fn scroll_by_moves_one_page_window(
        #[case] start: usize,
        #[case] step: isize,
        #[case] total: usize,
        #[case] expected: usize,
    ) {
        let mut host = EngineHost::new_two_player();
        let [player, _] = host.players;
        let first = host
            .snapshot()
            .players
            .first()
            .expect("two players")
            .hand
            .first()
            .expect("a card in hand")
            .clone();
        let mut fan = HandFan {
            cards: core::iter::repeat_n(first, total).collect(),
            offset: 0,
            player: Entity::from(player),
            on_card_click: None,
            on_hover: None,
            hovered: None,
            entering: Vec::new(),
            visible_max: layout::LANDSCAPE_HAND_VISIBLE_MAX,
            fan_width: layout::HAND_FAN_WIDTH,
        };
        fan.offset = fan.clamped_page_offset(start, total);
        fan.scroll_by(step);
        assert_eq!(fan.offset, expected);
    }
}

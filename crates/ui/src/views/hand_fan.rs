use atomic_delegate_macros::atomic_delegates;
use gpui::{AnyElement, Context, IntoElement, Render, SvgRenderer, Window};

use crate::CardView;
use crate::cards;
use crate::views;

pub struct HandFan {
    pub cards: Vec<CardView>,
    pub player: u32,
    pub on_card_click: Option<views::CardClickResolver>,
    pub hovered: Option<u64>,
    pub on_hover: Option<views::HoverResolver>,
    pub on_press: Option<views::PressResolver>,
    pub entering: Vec<u64>,
    pub hidden: Vec<u64>,
    pub scale: f32,
    pub card_height_design: f32,
    pub hover_scale: f32,
    pub hover_lift_design: f32,
}

#[atomic_delegates]
impl Render for HandFan {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

#[atomic_delegates]
impl HandFan {
    pub fn stride(visible: usize, scale: f32) -> f32 {}

    pub fn fan_strip(
        &self,
        cx: &Context<Self>,
        scale_factor: f32,
        renderer: &SvgRenderer,
    ) -> AnyElement {
    }
}

impl HandFan {
    pub fn retarget(&mut self, cards: Vec<CardView>) {
        self.entering = cards
            .iter()
            .filter(|card| !self.cards.iter().any(|old| old.id == card.id))
            .map(|card| card.id)
            .collect();
        self.cards = cards;
    }
}

#[atomic_delegates]
impl HandFan {
    pub(crate) fn rise_at(slot: f32, visible: usize, scale: f32) -> f32 {}

    pub(crate) fn tilt_at(slot: f32, visible: usize) -> f32 {}

    pub(crate) fn fan_hover(
        cx: &Context<views::HandFan>,
        report: Option<views::HoverResolver>,
        entity: u64,
    ) -> impl Fn(&bool, &mut gpui::Window, &mut gpui::App) + 'static {
    }
    pub(crate) fn press_down(
        press: Option<views::PressResolver>,
        entity: u64,
    ) -> impl Fn(&gpui::MouseDownEvent, &mut gpui::Window, &mut gpui::App) {
    }
    pub(crate) fn press_up(
        press: Option<views::PressResolver>,
        entity: u64,
    ) -> impl Fn(&gpui::MouseUpEvent, &mut gpui::Window, &mut gpui::App) {
    }
    pub(crate) fn fan_card_face(
        card: &CardView,
        slot: f32,
        spawn_from: f32,
        visible: usize,
        is_hovered: bool,
        scales: (f32, f32, f32, f32, bool),
        on_click: Option<views::ClickHandler>,
        cache: &cards::CardImageCache,
        scale_factor: f32,
        renderer: SvgRenderer,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn spread_for(fan_index: usize, hovered_slot: Option<usize>, scale: f32) -> f32 {}

    pub(crate) fn scaled_card_face(
        card: &CardView,
        scale: f32,
        card_height_design: f32,
        on_click: Option<views::ClickHandler>,
        scale_factor: f32,
        renderer: &SvgRenderer,
    ) -> gpui::AnyElement {
    }

    pub(crate) fn fan_card(
        &self,
        cx: &Context<Self>,
        card: &CardView,
        fan_index: usize,
        visible: usize,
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
    use crate::View;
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
                    player: 0,
                    on_card_click: None,
                    on_hover: None,
                    on_press: None,
                    hovered: None,
                    entering: Vec::new(),
                    hidden: Vec::new(),
                    scale: 1.0,
                    card_height_design: layout::HAND_CARD_HEIGHT_DESIGN,
                    hover_scale: 1.25,
                    hover_lift_design: layout::HAND_HOVER_LIFT_DESIGN,
                });
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let crowded_fan = PreviewElement {
            label: "15 cards in hand".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let fan = cx.new(|_| HandFan {
                    cards: large.clone(),
                    player: 0,
                    on_card_click: None,
                    on_hover: None,
                    on_press: None,
                    hovered: None,
                    entering: Vec::new(),
                    hidden: Vec::new(),
                    scale: 1.0,
                    card_height_design: layout::HAND_CARD_HEIGHT_DESIGN,
                    hover_scale: 1.25,
                    hover_lift_design: layout::HAND_HOVER_LIFT_DESIGN,
                });
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let hovered_fan = PreviewElement {
            label: "one card hovered".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let mut fan = testing::hand_fan_for_preview(7);
                fan.hovered = fan.cards.get(3).map(|card| card.id);
                let view: gpui::AnyView = cx.new(|_| fan).into();
                view.into_any_element()
            }),
        };
        let scene = testing::preview_scene(
            "hand_fan",
            Kind::Component,
            vec![closed_fan, crowded_fan, hovered_fan],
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
        let cards = View::from_snapshot(&host.snapshot(0), 0, 0, Vec::new())
            .players
            .into_iter()
            .next()
            .expect("two players")
            .hand;
        let fan = HandFan {
            cards,
            player: 0,
            on_card_click: None,
            on_hover: None,
            on_press: None,
            hovered: None,
            entering: Vec::new(),
            hidden: Vec::new(),
            scale: 1.0,
            card_height_design: layout::HAND_CARD_HEIGHT_DESIGN,
            hover_scale: 1.25,
            hover_lift_design: layout::HAND_HOVER_LIFT_DESIGN,
        };
        assert_eq!(fan.cards.len(), 7);
        assert_eq!(fan.card_height_design, 209.0);
        assert_eq!(fan.hover_scale, 1.25);
        assert_eq!(HandFan::scalar_count(7), 7.0);
    }

    #[test]
    fn hand_fan_ui_mp4_preview() {
        let config = testing::preview_config(1280, 400);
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
            fan.cards.last().map(|card| card.id).as_ref()
        );
        let same = fan.cards.clone();
        fan.retarget(same);
        assert_eq!(fan.entering.len(), 0);
    }
}

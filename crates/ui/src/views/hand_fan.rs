use std::ops::Range;

use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use gpui::{AnyElement, Context, IntoElement, Render, ScrollDelta, Window};

use crate::CardSnapshot;
use crate::views;

pub struct HandFan {
    pub cards: Vec<CardSnapshot>,
    pub offset: usize,
    pub player: Entity,
    pub on_card_click: Option<views::CardClickResolver>,
}

#[atomic_delegates]
impl Render for HandFan {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {}
}

#[atomic_delegates]
impl HandFan {
    pub fn stride(visible: usize) -> f32 {}

    pub fn rise(index: usize, visible: usize) -> f32 {}

    pub fn thumb_geometry(track_width: f32, offset: usize, total: usize) -> (f32, f32) {}

    pub fn scroll_step(delta: &ScrollDelta) -> isize {}

    pub fn fan_strip(&self) -> AnyElement {}

    pub fn page_slider(&self, cx: &Context<Self>) -> AnyElement {}
}

#[rustfmt::skip]
impl HandFan {
    pub fn visible_count(total: usize) -> usize { total.min(views::HAND_FAN_VISIBLE_MAX) }

    pub fn clamped_offset(offset: usize, total: usize) -> usize {
        offset.min(total.saturating_sub(Self::visible_count(total)))
    }
}

impl HandFan {
    pub fn visible_range(offset: usize, total: usize) -> Range<usize> {
        let start = Self::clamped_offset(offset, total);
        start..start.saturating_add(Self::visible_count(total))
    }

    pub fn retarget(&mut self, cards: Vec<CardSnapshot>) {
        self.offset = Self::clamped_offset(self.offset, cards.len());
        self.cards = cards;
    }

    pub fn scroll_by(&mut self, step: isize) {
        let total = self.cards.len();
        self.offset = Self::clamped_offset(self.offset.saturating_add_signed(step), total);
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
    use lele_preview_core::scene::Kind;
    use rstest::rstest;

    use crate::EngineHost;
    use crate::testing;
    use crate::testing::PreviewElement;

    use super::HandFan;

    #[test]
    fn hand_fan_ui_png_preview() {
        let config = testing::preview_config(1280, 400);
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
                });
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
        let scene =
            testing::preview_scene("hand_fan", Kind::Component, vec![closed_fan, paged_fan]);
        scene.run(&config).expect("hand fan PNG previews");
    }

    #[rstest]
    #[case::count_1_preview(1)]
    #[case::count_2_preview(2)]
    #[case::count_3_preview(3)]
    #[case::count_5_preview(5)]
    #[case::count_7_preview(7)]
    #[case::count_10_preview(10)]
    #[case::count_15_preview(15)]
    #[case::count_30_preview(30)]
    #[case::count_60_preview(60)]
    fn hand_fan_card_counts_preview(#[case] count: usize) {
        let config = testing::preview_config(1280, 400);
        let warming = PreviewElement {
            label: "warming up".to_owned(),
            build: Box::new(move |cx: &mut App| {
                let fan = cx.new(|_| testing::hand_fan_for_preview(count));
                let view: gpui::AnyView = fan.into();
                view.into_any_element()
            }),
        };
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
            vec![warming, labelled],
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
        };
        assert_eq!(fan.cards.len(), 7);
        assert_eq!(fan.offset, 0);
        assert_eq!(HandFan::visible_count(fan.cards.len()), 7);
        assert_eq!(HandFan::scalar_count(7), 7.0);
    }

    #[rstest]
    #[case(0, 0)]
    #[case(1, 1)]
    #[case(10, 10)]
    #[case(11, 10)]
    #[case(60, 10)]
    fn visible_count_caps_at_the_fan_limit(#[case] total: usize, #[case] expected: usize) {
        assert_eq!(HandFan::visible_count(total), expected);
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
    fn clamped_offset_stays_inside_the_page_window(
        #[case] offset: usize,
        #[case] total: usize,
        #[case] expected: usize,
    ) {
        assert_eq!(HandFan::clamped_offset(offset, total), expected);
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
    fn visible_range_covers_one_page(
        #[case] offset: usize,
        #[case] total: usize,
        #[case] expected: Range<usize>,
    ) {
        assert_eq!(HandFan::visible_range(offset, total), expected);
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
        };
        fan.offset = HandFan::clamped_offset(start, total);
        fan.scroll_by(step);
        assert_eq!(fan.offset, expected);
    }
}

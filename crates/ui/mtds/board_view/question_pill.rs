use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, px, rgb, rgba};

use crate::constants;
use crate::layout;
use crate::views;
use crate::{BoardLayout, BoardView, View};

pub fn question_pill(
    board: &View,
    layout: &BoardLayout,
    selected_count: usize,
    damage_left: Option<u32>,
) -> Option<AnyElement> {
    let question = board.question.as_ref()?;
    let scale = layout.scale;
    let (centre_x, centre_y) = match layout.orientation {
        layout::Orientation::Landscape => (layout::QUESTION_CENTRE_X, layout::QUESTION_CENTRE_Y),
        layout::Orientation::Portrait => (
            layout::PORTRAIT_QUESTION_CENTRE_X,
            layout::PORTRAIT_QUESTION_CENTRE_Y,
        ),
    };
    let centre = layout.point(
        centre_x,
        centre_y,
        layout::HorizontalAnchor::Centre,
        layout::VerticalAnchor::Centre,
    );
    let suffix = damage_left.map_or_else(
        || {
            if question.maximum > question.minimum || question.maximum > 1 {
                format!(
                    "{} of {}",
                    u32::try_from(selected_count).unwrap_or(u32::MAX),
                    question.maximum
                )
            } else {
                "1 of 1".to_owned()
            }
        },
        |left| format!("{left} left"),
    );
    Some(
        div()
            .absolute()
            .left(px(0.0))
            .top(px(20.0f32.mul_add(-scale, centre.y)))
            .w(px(layout.viewport_width))
            .flex()
            .justify_center()
            .child(
                div()
                    .rounded(px(20.0 * scale))
                    .bg(rgba(views::PANEL_BACKGROUND))
                    .border(px(1.5 * scale))
                    .border_color(rgb(constants::BRASS))
                    .px(px(20.0 * scale))
                    .py(px(9.0 * scale))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0 * scale))
                    .shadow(vec![
                        gpui::BoxShadow::new(
                            px(0.0),
                            px(4.0 * scale),
                            gpui::rgba(views::CARD_SHADOW).into(),
                        )
                        .blur_radius(px(14.0 * scale)),
                    ])
                    .font_family("Inter")
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(15.0 * scale))
                    .text_color(rgb(constants::CHOICE_TEXT))
                    .child(BoardView::choice_label(board).unwrap_or_default())
                    .child(
                        div()
                            .font_family("Inter")
                            .font_weight(FontWeight::NORMAL)
                            .text_size(px(12.0 * scale))
                            .text_color(rgba(views::TEXT_SUBDUED))
                            .child(suffix),
                    ),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::question_pill;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        assert!(question_pill(&view.view, &layout, 0, None).is_none());
    }
}

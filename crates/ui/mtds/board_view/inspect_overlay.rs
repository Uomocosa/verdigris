use std::rc::Rc;

use gpui::{
    AnyElement, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};

use crate::cards;
use crate::constants;
use crate::layout;
use crate::views;
use crate::{BoardSnapshot, BoardView, CardSnapshot};

pub fn inspect_overlay(
    card: &CardSnapshot,
    layout: &layout::BoardLayout,
    board: &BoardSnapshot,
    on_hover: &views::HoverResolver,
) -> AnyElement {
    let panel = BoardView::inspect_panel(card, layout);
    let entity = card.entity;
    let report = Rc::clone(on_hover);
    let keep = move |is_hovered: &bool, window: &mut Window, cx: &mut gpui::App| {
        let next = is_hovered.then_some(entity);
        report(&next, window, cx);
    };
    match layout.orientation {
        layout::Orientation::Landscape => div()
            .absolute()
            .right(px(16.0))
            .top(px(0.0))
            .bottom(px(0.0))
            .flex()
            .flex_col()
            .justify_center()
            .child(div().id(("inspect-panel", entity.to_bits())).on_hover(keep).child(panel))
            .into_any_element(),
        layout::Orientation::Portrait => {
            let scale = layout.scale;
            let panel_width = constants::PORTRAIT_INSPECT_CARD_WIDTH * scale;
            let panel_height = cards::HandCard::height_for(panel_width);
            let centre = BoardView::hovered_centre(board, layout, card);
            let margin = 24.0 * scale;
            let left = if centre.x <= layout.viewport_width * 0.5 {
                layout.viewport_width - margin - panel_width
            } else {
                margin
            };
            let top = panel_height.mul_add(-0.5, layout.midline_y()).clamp(
                margin,
                (layout.viewport_height - margin - panel_height).max(margin),
            );
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .child(div().id(("inspect-panel", entity.to_bits())).on_hover(keep).child(panel))
                .into_any_element()
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::cards;
    use crate::constants;
    use crate::layout;
    use crate::testing;
    use crate::testing::CardPreviewState;
    use crate::views;
    use crate::{BoardView, EngineHost};

    use super::inspect_overlay;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let report: views::HoverResolver = Rc::new(|_, _, _| {});
        let view = BoardView::from(EngineHost::new_two_player());
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        inspect_overlay(&card, &layout, &view.snapshot, &report);
        assert_eq!(card.name(), "Grizzly Bears");
    }

    #[test]
    fn portrait_overlay_sits_away_from_the_hovered_card_in_the_middle() {
        let report: views::HoverResolver = Rc::new(|_, _, _| {});
        let mut host = testing::engine_for_preview(testing::PreviewBoardState::BusyBoard);
        let board = host.snapshot();
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let own = board.players.first().expect("two players");
        let creature = own
            .battlefield
            .iter()
            .find(|card| card.name() == "Grizzly Bears")
            .expect("own creature");
        inspect_overlay(creature, &layout, &board, &report);
        let centre = BoardView::hovered_centre(&board, &layout, creature);
        assert_eq!(centre.y, 123.2_f32.mul_add(0.5, 578.0));
        let panel_width = constants::PORTRAIT_INSPECT_CARD_WIDTH;
        let panel_height = cards::HandCard::height_for(panel_width);
        let midline = layout.midline_y();
        assert!(panel_height.mul_add(-0.5, midline) >= 0.0);
        assert!(panel_height.mul_add(0.5, midline) < 1022.0);
        assert_eq!(creature.name(), "Grizzly Bears");
    }
}

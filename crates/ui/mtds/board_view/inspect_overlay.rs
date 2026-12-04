use std::rc::Rc;

use gpui::{
    AnyElement, InteractiveElement as _, IntoElement, ParentElement,
    StatefulInteractiveElement as _, Styled, Window, div, px,
};

use crate::layout;
use crate::views;
use crate::{BoardView, CardSnapshot};

pub fn inspect_overlay(
    card: &CardSnapshot,
    orientation: layout::Orientation,
    on_hover: &views::HoverResolver,
) -> AnyElement {
    let panel = BoardView::inspect_panel(card);
    let entity = card.entity;
    let report = Rc::clone(on_hover);
    let keep = move |is_hovered: &bool, window: &mut Window, cx: &mut gpui::App| {
        let next = is_hovered.then_some(entity);
        report(&next, window, cx);
    };
    match orientation {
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
        layout::Orientation::Portrait => div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(div().id(("inspect-panel", entity.to_bits())).on_hover(keep).child(panel))
            .into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use crate::layout;
    use crate::testing;
    use crate::testing::CardPreviewState;
    use crate::views;

    use super::inspect_overlay;

    #[test]
    fn test_usage() {
        let card = testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let report: views::HoverResolver = Rc::new(|_, _, _| {});
        inspect_overlay(&card, layout::Orientation::Landscape, &report);
        assert_eq!(card.name(), "Grizzly Bears");
    }

    #[test]
    fn portrait_overlay_centres_the_inspected_card() {
        let card = testing::card_snapshot_for_preview(CardPreviewState::UntappedGrizzlyBears);
        let report: views::HoverResolver = Rc::new(|_, _, _| {});
        inspect_overlay(&card, layout::Orientation::Portrait, &report);
        assert_eq!(card.name(), "Grizzly Bears");
    }
}

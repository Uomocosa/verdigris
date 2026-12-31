use std::rc::Rc;

use gpui::{
    AnyElement, ClickEvent, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::layout;
use crate::views;
use crate::{BoardLayout, View};

pub fn command_overlay(
    board: &View,
    layout: &BoardLayout,
    on_card_click: &views::CardClickResolver,
    on_hover: &views::HoverResolver,
) -> Vec<AnyElement> {
    let mut elements: Vec<AnyElement> = Vec::new();
    for player in &board.players {
        let Some(commander) = player.command_zone.first() else {
            continue;
        };
        let is_opponent = player.seat == 1;
        let pile = layout.pile_rect(is_opponent, false);
        let rect = if is_opponent {
            layout::Rect {
                x: 16.0f32.mul_add(-layout.scale, pile.x - pile.width),
                y: pile.y,
                width: pile.width,
                height: pile.height,
            }
        } else {
            layout::Rect {
                x: pile.x,
                y: 16.0f32.mul_add(-layout.scale, pile.y - pile.height),
                width: pile.width,
                height: pile.height,
            }
        };
        let target = views::CardClickTarget {
            card: commander.clone(),
            player: player.seat,
            zone: *verdigris_rule_engine::COMMAND_ZONE,
        };
        let resolver = Rc::clone(on_card_click);
        let handler: views::ClickHandler = Rc::new(
            move |_event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                resolver(&target, window, app);
            },
        );
        let commander_id = commander.id;
        let hover = Rc::clone(on_hover);
        elements.push(
            div()
                .id(("command-zone", commander_id))
                .absolute()
                .left(px(rect.x))
                .top(px(rect.y))
                .on_hover(
                    move |is_hovered: &bool, window: &mut Window, app: &mut gpui::App| {
                        let next = is_hovered.then_some(commander_id);
                        hover(&next, window, app);
                    },
                )
                .on_click(
                    move |event: &ClickEvent, window: &mut Window, app: &mut gpui::App| {
                        handler(event, window, app);
                    },
                )
                .child(views::CountStack {
                    label: "Commander".to_owned(),
                    count: player.command_zone.len(),
                    top: Some(commander.clone()),
                    card_height: rect.height,
                    on_hover: None,
                    hidden_top: false,
                })
                .into_any_element(),
        );
    }
    let _ = layout::Rect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };
    elements
}

#[cfg(test)]
mod tests {
    use crate::views;
    use std::rc::Rc;

    use super::command_overlay;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let no_click: views::CardClickResolver = Rc::new(|_, _, _| {});
        let no_hover: views::HoverResolver = Rc::new(|_, _, _| {});
        let elements = command_overlay(&view.view, &layout, &no_click, &no_hover);
        assert!(
            elements.is_empty(),
            "no commander in a 1v1 game: nothing drawn"
        );
    }
}

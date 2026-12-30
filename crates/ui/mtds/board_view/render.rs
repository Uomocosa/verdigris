use std::rc::Rc;

use bevy::prelude::Entity;
use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Styled,
    Window, div, rgb,
};

use crate::BoardLayout;
use crate::BoardView;
use crate::constants::{MAT_EDGE, TEXT};
use crate::views::{self, CardClickResolver, CardClickTarget, ClickHandler, HoverResolver};

pub fn render(view: &BoardView, window: &Window, cx: &Context<BoardView>) -> impl IntoElement {
    let about = BoardView::about_handlers(cx);
    let first_run = BoardView::first_run_handlers(cx);
    let resolver: CardClickResolver = Rc::new(cx.listener(
        |view: &mut BoardView, target: &CardClickTarget, _window, cx| {
            view.click_card(target, cx);
        },
    ));
    let hovered: HoverResolver = Rc::new(cx.listener(
        |view: &mut BoardView, entity: &Option<Entity>, _window, cx| {
            view.hovered = *entity;
            cx.notify();
        },
    ));
    let on_pass: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.pass_priority(cx);
        }));
    let on_next: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.next_step(cx);
        }));
    let on_attack: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.attack_all(cx);
        }));
    let on_new: ClickHandler =
        Rc::new(cx.listener(|view: &mut BoardView, _: &ClickEvent, _, cx| {
            view.new_game(cx);
        }));
    let viewport = window.viewport_size();
    let width = f32::from(viewport.width);
    let height = f32::from(viewport.height);
    let layout = BoardLayout::from_viewport(width, height);
    let available_width = (width - 64.0).max(1.0);
    let (opponent, active) = BoardView::scaled_areas(
        &view.snapshot,
        &layout,
        available_width,
        height,
        &resolver,
        &hovered,
    );

    let game_over = view.snapshot.is_game_over;
    let can_attack = !game_over && BoardView::attack_action(&view.snapshot).is_some();
    let has_priority = view.snapshot.priority_player == Some(view.snapshot.players[0].id);
    let action_bar = views::ActionBar {
        can_attack,
        has_priority,
        on_pass: if game_over { None } else { Some(on_pass) },
        on_next: if game_over { None } else { Some(on_next) },
        on_attack: if can_attack { Some(on_attack) } else { None },
        on_new_game: Some(on_new),
    };

    let mut root = div()
        .flex()
        .flex_col()
        .size_full()
        .relative()
        .bg(rgb(MAT_EDGE))
        .text_color(rgb(TEXT))
        .font_family("Inter")
        .child(BoardView::mat(width, height))
        .child(BoardView::midline(width, height, height * 0.5))
        .child(opponent)
        .child(active)
        .children(BoardView::phase_bar(
            &view.snapshot,
            view.toast.clone(),
            action_bar,
            layout.orientation,
            height,
        ));
    if let Some(inspected) = view.hovered_card() {
        root = root.child(BoardView::inspect_overlay(
            &inspected,
            layout.orientation,
            &hovered,
        ));
    }
    if let Some(overlay) = BoardView::win_overlay(&view.snapshot) {
        root = root.child(overlay);
    }
    if let Some(handle) = &view.about_focus {
        root = root.track_focus(handle);
    }
    let escape = about.escape.clone();
    root = root.capture_key_down(
        move |event: &KeyDownEvent, window: &mut Window, cx: &mut gpui::App| {
            escape(event, window, cx);
        },
    );
    root = root.child(BoardView::info_button(about.toggle.clone()));
    if let Some(overlay) = view.about_overlay(cx, &about) {
        root = root.child(overlay);
    }
    if let Some(overlay) = view.first_run_overlay(&first_run) {
        root = root.child(overlay);
    }
    root
}

// no test_usage necessary

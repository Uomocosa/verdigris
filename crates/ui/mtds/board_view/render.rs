use std::rc::Rc;

use bevy::prelude::Entity;
use gpui::{
    ClickEvent, Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Styled,
    Window, div, rgb,
};

use crate::BoardLayout;
use crate::BoardView;
use crate::cards;
use crate::constants::{MAT_EDGE, TEXT};
use crate::views::{CardClickResolver, CardClickTarget, ClickHandler, HoverResolver};

pub fn render(view: &mut BoardView, window: &Window, cx: &Context<BoardView>) -> impl IntoElement {
    let (about, first_run) = (
        BoardView::about_handlers(cx),
        BoardView::first_run_handlers(cx),
    );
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
    let (width, height) = (
        f32::from(window.viewport_size().width),
        f32::from(window.viewport_size().height),
    );
    let layout = BoardLayout::from_viewport(width, height);
    let (hidden, life_from) = view.expire_motion(width, height);
    let (opponent, active) = BoardView::scaled_areas(
        &view.snapshot,
        &layout,
        &resolver,
        &hovered,
        &hidden,
        &life_from,
    );

    let action_bar = BoardView::action_bar_for(view, &layout, on_pass, on_next, on_attack);

    let mut root = div()
        .size_full()
        .relative()
        .bg(rgb(MAT_EDGE))
        .text_color(rgb(TEXT))
        .font_family("Inter")
        .child(BoardView::mat(&layout))
        .child(BoardView::midline(&layout))
        .child(div().absolute().inset_0().child(opponent))
        .child(div().absolute().inset_0().child(active))
        .children(BoardView::phase_bar(
            &view.snapshot,
            view.toast.clone(),
            action_bar,
            &layout,
        ));
    if let Some(handle) = &view.about_focus {
        root = root.track_focus(handle);
    }
    let escape = about.escape.clone();
    root = root.capture_key_down(
        move |event: &KeyDownEvent, window: &mut Window, cx: &mut gpui::App| {
            escape(event, window, cx);
        },
    );
    root = root.child(BoardView::info_button(about.toggle.clone(), &layout));
    root = root.child(BoardView::new_game_button(on_new, &layout));
    if let Some(inspected) = view.hovered_card() {
        root = root.child(BoardView::inspect_overlay(
            &inspected,
            &layout,
            &view.snapshot,
        ));
    }
    if !view.motion.is_empty() {
        let cache = cx
            .try_global::<cards::CardImageCache>()
            .cloned()
            .unwrap_or_else(cards::CardImageCache::offline);
        root = root.child(BoardView::motion_child(view, window.scale_factor(), cache));
    }
    if let Some(overlay) = BoardView::win_overlay(&view.snapshot) {
        root = root.child(overlay);
    }
    if let Some(overlay) = view.about_overlay(cx, &about) {
        root = root.child(overlay);
    }
    if let Some(overlay) = view.first_run_overlay(&first_run) {
        root = root.child(overlay);
    }
    root
}

// no test_usage necessary

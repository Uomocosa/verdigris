use gpui::{
    Context, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Styled, Window, div, rgb,
};

use crate::constants::{MAT_EDGE, TEXT};
use crate::{BoardLayout, BoardView};

pub fn render(view: &mut BoardView, window: &Window, cx: &Context<BoardView>) -> impl IntoElement {
    let (about, first_run) = (
        BoardView::about_handlers(cx),
        BoardView::first_run_handlers(cx),
    );
    let (resolver, hovered, pressed) = BoardView::card_handlers(cx);
    let (on_pass, on_next, on_attack, on_confirm, on_new) = BoardView::button_handlers(cx);
    let (on_concede, on_move, on_damage, on_stack) = BoardView::move_handlers(cx);
    let viewport = window.viewport_size();
    let (width, height) = (f32::from(viewport.width), f32::from(viewport.height));
    let layout = BoardLayout::from_viewport(width, height);
    view.sync_from_online();
    view.last_layout.clone_from(&layout);
    if view.online_is_empty_table() {
        return BoardView::online_empty_root(&layout, width, height, about.escape.clone());
    }
    let (hidden, life, pulse_elapsed, life_elapsed) = view.expire_motion(width, height);
    BoardView::begin_motion_if_pending(view);
    let annotated = view.annotated_view();
    let armed = view.concede_armed();
    let clickables = BoardView::clickables(
        &view.view,
        &layout,
        view.card_menu,
        &view.selected_moves,
        armed,
        &view.damage_amounts,
    );
    view.publish_online_elements(&clickables);
    let (opponent, active) = BoardView::scaled_areas(
        &annotated,
        &layout,
        &resolver,
        &hovered,
        &pressed,
        &hidden,
        &life,
        life_elapsed,
        pulse_elapsed,
    );

    let action_bar =
        BoardView::action_bar_for(view, &layout, on_pass, on_next, on_attack, on_confirm);

    let concede_armed = view.concede_armed();
    let has_damage = view.view.moves.iter().any(|c| c.kind == verdigris_server::MoveKind::Damage);
    let damage_left = has_damage.then(|| view.damage_left());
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
        .children(BoardView::command_overlay(
            &annotated, &layout, &resolver, &hovered,
        ))
        .children(BoardView::phase_bar(
            &view.view,
            view.toast.clone(),
            action_bar,
            &layout,
        ));
    root = root.children(BoardView::board_overlays(
        view,
        &annotated,
        &layout,
        &clickables,
        &on_stack,
        &on_move,
        &on_damage,
        damage_left,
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
    root = root.child(BoardView::concede_button(
        on_concede,
        &layout,
        concede_armed,
    ));
    root = root.children(BoardView::portrait_click_targets(view, &layout, cx));
    root = root.children(BoardView::end_overlays(
        view, &layout, window, cx, &about, &first_run,
    ));
    if view.is_online() {
        root = root.children(BoardView::online_overlay(width, height));
    }
    root
}

// no test_usage necessary

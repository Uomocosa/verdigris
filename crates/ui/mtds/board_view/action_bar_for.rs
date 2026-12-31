use verdigris_server::MoveKind;

use crate::BoardView;
use crate::layout;
use crate::views::{self, ClickHandler};

pub fn action_bar_for(
    view: &BoardView,
    layout: &layout::BoardLayout,
    on_pass: ClickHandler,
    on_next: ClickHandler,
    on_attack: ClickHandler,
    on_confirm: ClickHandler,
) -> views::ActionBar {
    let game_over = view.view.is_game_over;
    let can_attack =
        !game_over && view.view.moves.iter().any(|candidate| candidate.kind == MoveKind::Attacker);
    let (primary_label, primary_enabled) =
        BoardView::primary_label(&view.view, &view.selected_moves, &view.damage_amounts);
    views::ActionBar {
        can_attack,
        primary_label,
        primary_enabled: primary_enabled && !game_over,
        on_pass: if game_over { None } else { Some(on_pass) },
        on_next: if game_over { None } else { Some(on_next) },
        on_attack: if can_attack { Some(on_attack) } else { None },
        on_confirm: if game_over { None } else { Some(on_confirm) },
        scale: layout.scale,
    }
}

// no test_usage necessary

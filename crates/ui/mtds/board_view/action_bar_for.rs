use crate::BoardView;
use crate::layout;
use crate::views::{self, ClickHandler};

pub fn action_bar_for(
    view: &BoardView,
    layout: &layout::BoardLayout,
    on_pass: ClickHandler,
    on_next: ClickHandler,
    on_attack: ClickHandler,
) -> views::ActionBar {
    let game_over = view.snapshot.is_game_over;
    let can_attack = !game_over && BoardView::attack_action(&view.snapshot).is_some();
    views::ActionBar {
        can_attack,
        on_pass: if game_over { None } else { Some(on_pass) },
        on_next: if game_over { None } else { Some(on_next) },
        on_attack: if can_attack { Some(on_attack) } else { None },
        scale: layout.scale,
    }
}

// no test_usage necessary

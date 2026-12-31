use crate::BoardView;

pub fn click_by_name(view: &mut BoardView, name: &str) -> Result<(), String> {
    let layout = view.last_layout.clone();
    let armed = view.concede_armed();
    let clickables = BoardView::clickables(
        &view.view,
        &layout,
        view.card_menu,
        &view.selected_moves,
        armed,
        &view.damage_amounts,
    );
    let Some(clickable) = clickables.iter().find(|item| item.name == name).cloned() else {
        return Err(format!("nothing clickable named {name:?}"));
    };
    view.activate_clickable(&clickable, &layout)
}

// no test_usage necessary

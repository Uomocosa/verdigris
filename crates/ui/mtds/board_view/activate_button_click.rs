use crate::Session;
use crate::views;
use verdigris_server::MoveKind;

use crate::BoardView;
use views::Clickable;

pub fn activate_button_click(view: &mut BoardView, clickable: &Clickable) -> Result<(), String> {
    if clickable.name.ends_with(" minus") {
        if let Some(number) = clickable.move_number {
            view.damage_adjust(number, -1);
        }
        return Ok(());
    }
    if clickable.name.ends_with(" plus") {
        if let Some(number) = clickable.move_number {
            view.damage_adjust(number, 1);
        }
        return Ok(());
    }
    match clickable.name.as_str() {
        "Pass" => view
            .number_of_kind(&MoveKind::Pass)
            .map_or(Ok(()), |pass| view.take_moves(&[pass], &[])),
        "Pass until something happens" => {
            if view.is_online() {
                Session::with_global(|session| {
                    session.queue_set_auto_pass(true);
                });
                return view
                    .number_of_kind(&MoveKind::Pass)
                    .map_or(Ok(()), |pass| view.take_moves(&[pass], &[]));
            }
            view.game.set_auto_pass(0, true);
            view.refresh_from_source();
            if let Some(pass) = view
                .view
                .moves
                .iter()
                .find(|candidate| candidate.kind == MoveKind::Pass)
                .map(|candidate| candidate.number)
            {
                let result = view.take_moves(&[pass], &[]);
                view.refresh_from_source();
                result
            } else {
                view.refresh_from_source();
                Ok(())
            }
        }
        "Attack with all" => {
            view.selected_moves = view
                .view
                .moves
                .iter()
                .filter(|candidate| candidate.kind == MoveKind::Attacker)
                .map(|candidate| candidate.number)
                .collect();
            view.confirm_selection()
        }
        "New game" => {
            view.new_game_from_source();
            Ok(())
        }
        "Info" => {
            view.is_about_open = !view.is_about_open;
            Ok(())
        }
        "Concede" => {
            view.concede_until_us = Some(view.now_us().saturating_add(3_000_000));
            Ok(())
        }
        "Really concede?" => {
            let armed = view.concede_until_us.is_some_and(|deadline| view.now_us() <= deadline);
            view.concede_until_us = None;
            if armed {
                view.number_of_kind(&MoveKind::Concede)
                    .map_or(Ok(()), |concede| view.take_moves(&[concede], &[]))
            } else {
                view.concede_until_us = Some(view.now_us().saturating_add(3_000_000));
                Ok(())
            }
        }
        "Attack" | "No attack" | "Block" | "No block" | "Done" => view.confirm_selection(),
        _ => Ok(()),
    }
}

// no test_usage necessary

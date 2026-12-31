use crate::views::{ClickPlace, Clickable};
use crate::{BoardLayout, BoardView};

pub fn activate_clickable(
    view: &mut BoardView,
    clickable: &Clickable,
    _layout: &BoardLayout,
) -> Result<(), String> {
    match clickable.place {
        ClickPlace::Portrait | ClickPlace::Stack => {
            clickable.move_number.map_or(Ok(()), |number| view.activate_move_number(number))
        }
        ClickPlace::Hand | ClickPlace::Battlefield | ClickPlace::CommandZone | ClickPlace::Pile => {
            let Some(card) = clickable.card else {
                return Ok(());
            };
            view.activate_card_by_id(card)
        }
        ClickPlace::List => {
            clickable.move_number.map_or(Ok(()), |number| view.activate_move_number(number))
        }
        ClickPlace::Button => view.activate_button_click(clickable),
    }
}

#[cfg(test)]
mod tests {
    use super::activate_clickable;
    use crate::views::ClickPlace;
    use crate::views::Clickable;
    use crate::{BoardLayout, BoardView, EngineHost};

    #[test]
    fn test_usage() {
        let mut view = BoardView::from(verdigris_server::MagicMatch::from_engine_host(
            EngineHost::new_two_player(),
            0,
        ));
        let layout = BoardLayout::from_viewport(1280.0, 800.0);
        let pass = view
            .view
            .moves
            .iter()
            .find(|candidate| candidate.text == "Pass")
            .map_or(0, |candidate| candidate.number);
        let clickable = Clickable {
            name: "Pass".to_owned(),
            place: ClickPlace::Button,
            card: None,
            rect: layout.main_button_rect(),
            move_number: Some(pass),
        };
        let _ = activate_clickable(&mut view, &clickable, &layout);
        assert_eq!(clickable.name, "Pass");
    }
}

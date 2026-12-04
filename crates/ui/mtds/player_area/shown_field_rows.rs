use crate::CardVisibility;
use crate::layout;
use crate::views;

pub fn shown_field_rows(
    area: &views::PlayerArea,
    layout: &layout::BoardLayout,
) -> Vec<Vec<layout::FieldSlot>> {
    let mut rows = layout.rows(&area.battlefield);
    if area.is_opponent {
        rows.reverse();
    }
    rows.into_iter()
        .map(|(_, slots)| {
            slots
                .into_iter()
                .filter(|slot| {
                    let top = match slot {
                        layout::FieldSlot::Single(card)
                        | layout::FieldSlot::Group { top: card, .. } => card,
                    };
                    top.visibility != CardVisibility::Hidden
                })
                .collect::<Vec<layout::FieldSlot>>()
        })
        .filter(|shown: &Vec<layout::FieldSlot>| !shown.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::layout;
    use crate::testing;

    use super::shown_field_rows;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot =
            testing::player_snapshot_for_preview(testing::PlayerAreaPreviewState::OpeningSeat);
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(
            shown_field_rows(&area, &layout),
            Vec::<Vec<layout::FieldSlot>>::new()
        );
    }

    #[test]
    fn hidden_cards_leave_no_rows() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        assert_eq!(shown_field_rows(&area, &layout).len(), 1);
    }
}

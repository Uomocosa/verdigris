use crate::CardVisibility;
use crate::layout;
use crate::views;

pub fn shown_field_rows(
    area: &views::PlayerArea,
    layout: &layout::BoardLayout,
) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    layout
        .rows(&area.battlefield)
        .into_iter()
        .map(|(row, slots)| {
            (
                row,
                slots
                    .into_iter()
                    .filter(|slot| {
                        let top = match slot {
                            layout::FieldSlot::Single(card)
                            | layout::FieldSlot::Group { top: card, .. } => card,
                        };
                        top.visibility != CardVisibility::Hidden
                    })
                    .collect::<Vec<layout::FieldSlot>>(),
            )
        })
        .filter(|(_, shown): &(layout::FieldRow, Vec<layout::FieldSlot>)| !shown.is_empty())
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
            Vec::<(layout::FieldRow, Vec<layout::FieldSlot>)>::new()
        );
    }

    #[test]
    fn hidden_cards_leave_no_rows() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let snapshot = testing::player_snapshot_for_preview(
            testing::PlayerAreaPreviewState::DamagedSeatWithTappedCreature,
        );
        let area = testing::player_area_for_preview(&snapshot);
        let shown = shown_field_rows(&area, &layout);
        assert_eq!(shown.len(), 1);
        let (only_row, _) = &shown[0];
        assert_eq!(*only_row, layout::FieldRow::Creatures);
    }
}

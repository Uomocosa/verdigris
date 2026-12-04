use crate::CardSnapshot;
use crate::layout;

pub fn rows(
    layout: &layout::BoardLayout,
    battlefield: &[CardSnapshot],
) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    let mut slots_by_row: Vec<(layout::FieldRow, Vec<(CardSnapshot, usize)>)> =
        layout.row_order_mine.iter().map(|row| (*row, Vec::new())).collect();

    for card in battlefield {
        let row = if card.power_toughness.is_some() {
            layout::FieldRow::Creatures
        } else if card.is_land {
            layout::FieldRow::Lands
        } else {
            layout::FieldRow::Other
        };
        let row = if layout.orientation == layout::Orientation::Portrait
            && row == layout::FieldRow::Other
        {
            layout::FieldRow::Creatures
        } else {
            row
        };
        let Some((_, slots)) = slots_by_row.iter_mut().find(|(candidate, _)| *candidate == row)
        else {
            continue;
        };
        if card.is_land && layout.group_identical_lands {
            let existing = slots.iter_mut().find(|(top, _)| {
                top.name == card.name && top.is_land == card.is_land && top.tapped == card.tapped
            });
            if let Some((_, count)) = existing {
                *count = count.saturating_add(1);
                continue;
            }
        }
        slots.push((card.clone(), 1));
    }

    slots_by_row
        .into_iter()
        .filter_map(|(row, slots)| {
            if slots.is_empty() {
                return None;
            }
            let slots = slots
                .into_iter()
                .map(|(top, count)| {
                    if count >= 2 {
                        layout::FieldSlot::Group { top, count }
                    } else {
                        layout::FieldSlot::Single(top)
                    }
                })
                .collect();
            Some((row, slots))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::CardSnapshot;
    use crate::layout;
    use crate::testing;

    use super::rows;

    #[test]
    fn test_usage() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let bears =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);

        let rows = rows(&layout, &[forest, bears]);

        assert_eq!(rows.len(), 2);
        let (creatures, creature_slots) = rows.first().expect("creatures row");
        assert_eq!(*creatures, layout::FieldRow::Creatures);
        assert!(matches!(
            creature_slots.first(),
            Some(layout::FieldSlot::Single(_))
        ));
        let (lands, land_slots) = rows.get(1).expect("lands row");
        assert_eq!(*lands, layout::FieldRow::Lands);
        assert!(matches!(
            land_slots.first(),
            Some(layout::FieldSlot::Single(_))
        ));
    }

    #[test]
    fn identical_untapped_lands_form_one_group() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let battlefield: Vec<CardSnapshot> = (0..5).map(|_| forest.clone()).collect();

        let rows = rows(&layout, &battlefield);

        let (row, slots) = rows.first().expect("lands row");
        assert_eq!(*row, layout::FieldRow::Lands);
        assert_eq!(slots.len(), 1);
        assert_eq!(
            slots.first(),
            Some(&layout::FieldSlot::Group {
                top: forest,
                count: 5
            })
        );
    }

    #[test]
    fn tapped_lands_stay_separate_from_untapped_groups() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let tapped = CardSnapshot {
            tapped: true,
            ..forest.clone()
        };
        let battlefield: Vec<CardSnapshot> =
            (0..4).map(|_| forest.clone()).chain(std::iter::once(tapped.clone())).collect();

        let rows = rows(&layout, &battlefield);

        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(
            slots,
            &vec![
                layout::FieldSlot::Group {
                    top: forest,
                    count: 4
                },
                layout::FieldSlot::Single(tapped),
            ]
        );
    }

    #[test]
    fn portrait_folds_other_cards_into_the_creatures_row() {
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let bears =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let other = CardSnapshot {
            name: "Lightning Bolt".to_string(),
            power_toughness: None,
            mana_cost: Vec::new(),
            type_line: String::new(),
            rules_text: Vec::new(),
            colors: Vec::new(),
            base_power_toughness: None,
            counters: Vec::new(),
            ..bears
        };
        let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);

        let rows = rows(&layout, &[other.clone(), bears.clone(), forest]);

        assert_eq!(rows.len(), 2);
        let (creatures, creature_slots) = rows.first().expect("creatures row");
        assert_eq!(*creatures, layout::FieldRow::Creatures);
        assert_eq!(
            creature_slots,
            &vec![
                layout::FieldSlot::Single(other),
                layout::FieldSlot::Single(bears),
            ]
        );
        assert!(rows.iter().all(|(row, _)| *row != layout::FieldRow::Other));
    }

    #[test]
    fn identical_non_lands_never_group() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let bears =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);

        let rows = rows(&layout, &[bears.clone(), bears.clone()]);

        let (_, slots) = rows.first().expect("creatures row");
        assert_eq!(
            slots,
            &vec![
                layout::FieldSlot::Single(bears.clone()),
                layout::FieldSlot::Single(bears),
            ]
        );
    }

    #[test]
    fn grouping_can_be_disabled() {
        let mut layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        layout.group_identical_lands = false;
        let forest = testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let battlefield: Vec<CardSnapshot> = (0..5).map(|_| forest.clone()).collect();

        let rows = rows(&layout, &battlefield);

        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(slots.len(), 5);
        assert!(slots.iter().all(|slot| matches!(slot, layout::FieldSlot::Single(_))));
    }
}

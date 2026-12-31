use crate::CardSnapshot;
use crate::layout;

const MAX_LAND_PILE: usize = 5;

pub fn rows(
    layout: &layout::BoardLayout,
    battlefield: &[CardSnapshot],
) -> Vec<(layout::FieldRow, Vec<layout::FieldSlot>)> {
    let same_land_pile = |top: &CardSnapshot, card: &CardSnapshot| {
        top.name() == card.name()
            && top.is_tapped() == card.is_tapped()
            && top.counters == card.counters
            && top.current_power_toughness == card.current_power_toughness
            && top.current_characteristics == card.current_characteristics
    };
    let lands_rank = |card: &CardSnapshot| match (card.is_land(), card.is_tapped()) {
        (false, _) => 2,
        (true, true) => 1,
        (true, false) => 0,
    };
    let mut slots_by_row: Vec<(layout::FieldRow, Vec<(CardSnapshot, usize)>)> =
        layout.row_order_mine.iter().map(|row| (*row, Vec::new())).collect();

    for card in battlefield {
        let row = if card.is_creature() {
            layout::FieldRow::Creatures
        } else if card.is_land()
            || (card.has_mana_ability() && layout.orientation == layout::Orientation::Landscape)
        {
            layout::FieldRow::Lands
        } else {
            layout::FieldRow::Other
        };
        let Some((_, slots)) = slots_by_row.iter_mut().find(|(candidate, _)| *candidate == row)
        else {
            continue;
        };
        if card.is_land() && layout.group_identical_lands {
            let existing = slots
                .iter_mut()
                .find(|(top, count)| *count < MAX_LAND_PILE && same_land_pile(top, card));
            if let Some((_, count)) = existing {
                *count = count.saturating_add(1);
                continue;
            }
        }
        slots.push((card.clone(), 1));
    }

    slots_by_row
        .into_iter()
        .filter_map(|(row, mut slots)| {
            if slots.is_empty() {
                return None;
            }
            if row == layout::FieldRow::Lands {
                slots.sort_by_key(|(top, _)| lands_rank(top));
            }
            if row == layout::FieldRow::Other && layout.orientation == layout::Orientation::Portrait
            {
                slots.sort_by_key(|(top, _)| !top.has_mana_ability());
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
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::cards;
    use verdigris_rule_engine::testing::{BONESPLITTER, FOREST, THE_MIND_STONE};

    use crate::CardSnapshot;
    use crate::CardVisibility;
    use crate::layout;
    use crate::testing;
    use crate::testing::PreviewCard;

    use super::rows;

    #[test]
    fn test_usage() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let bears =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);

        let rows = rows(&layout, &[forest(), bears]);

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
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let battlefield: Vec<CardSnapshot> = (0..5).map(|_| forest()).collect();

        let rows = super::rows(&layout, &battlefield);

        let (row, slots) = rows.first().expect("lands row");
        assert_eq!(*row, layout::FieldRow::Lands);
        assert_eq!(slots.len(), 1);
        assert_eq!(
            slots.first(),
            Some(&layout::FieldSlot::Group {
                top: forest(),
                count: 5
            })
        );
    }

    #[test]
    fn lands_pile_in_groups_of_at_most_five() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        for (total, expected) in [(6, vec![5, 1]), (11, vec![5, 5, 1])] {
            let battlefield: Vec<CardSnapshot> = (0..total).map(|_| forest()).collect();
            let rows = super::rows(&layout, &battlefield);
            let (_, slots) = rows.first().expect("lands row");
            let counts: Vec<usize> = slots
                .iter()
                .map(|slot| match slot {
                    layout::FieldSlot::Single(_) => 1,
                    layout::FieldSlot::Group { count, .. } => *count,
                })
                .collect();
            assert_eq!(counts, expected, "{total} lands");
        }
    }

    #[test]
    fn a_land_with_a_counter_stands_alone() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let plain = forest();
        let countered = PreviewCard::new(plain.definition.clone().expect("a face-up forest"))
            .with_counter(PLUS_ONE_PLUS_ONE, 1)
            .build();
        let battlefield = vec![plain.clone(), plain, countered.clone(), countered.clone()];

        let rows = super::rows(&layout, &battlefield);
        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(
            slots,
            &vec![
                layout::FieldSlot::Group {
                    top: forest(),
                    count: 2
                },
                layout::FieldSlot::Group {
                    top: countered.clone(),
                    count: 2
                },
            ]
        );
        let battlefield = vec![forest(), countered];
        let rows = super::rows(&layout, &battlefield);
        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(slots.len(), 2);
        assert!(slots.iter().all(|slot| matches!(slot, layout::FieldSlot::Single(_))));
    }

    #[test]
    fn tapped_lands_stay_separate_from_untapped_groups() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let tapped =
            PreviewCard::new(forest().definition.expect("a face-up forest")).tapped().build();
        let battlefield: Vec<CardSnapshot> =
            (0..4).map(|_| forest()).chain(std::iter::once(tapped)).collect();

        let rows = super::rows(&layout, &battlefield);

        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(
            slots,
            &vec![
                layout::FieldSlot::Group {
                    top: forest(),
                    count: 4
                },
                layout::FieldSlot::Single(
                    PreviewCard::new(forest().definition.expect("a face-up forest"))
                        .tapped()
                        .build()
                ),
            ]
        );
    }

    #[test]
    fn mana_artifacts_stand_with_the_lands_and_other_artifacts_right() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let stone = PreviewCard::new((THE_MIND_STONE.definition)()).build();
        let bonesplitter = PreviewCard::new((BONESPLITTER.definition)()).build();

        let rows = rows(&layout, &[bonesplitter, stone, forest()]);

        let lands =
            rows.iter().find(|(row, _)| *row == layout::FieldRow::Lands).expect("lands row");
        assert_eq!(lands.1.len(), 2);
        assert!(matches!(&lands.1[0], layout::FieldSlot::Single(card) if card.name() == "Forest"));
        assert!(
            matches!(&lands.1[1], layout::FieldSlot::Single(card) if card.name() == "The Mind Stone")
        );
        let other =
            rows.iter().find(|(row, _)| *row == layout::FieldRow::Other).expect("other row");
        assert!(
            matches!(&other.1[0], layout::FieldSlot::Single(card) if card.name() == "Bonesplitter")
        );
    }

    #[test]
    fn portrait_mana_artifacts_stand_first_in_the_right_group() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let stone = PreviewCard::new((THE_MIND_STONE.definition)()).build();
        let bonesplitter = PreviewCard::new((BONESPLITTER.definition)()).build();

        let rows = rows(&layout, &[bonesplitter, stone.clone(), forest()]);

        let lands =
            rows.iter().find(|(row, _)| *row == layout::FieldRow::Lands).expect("lands row");
        assert_eq!(lands.1, vec![layout::FieldSlot::Single(forest())]);
        let other =
            rows.iter().find(|(row, _)| *row == layout::FieldRow::Other).expect("other row");
        assert_eq!(
            other.1,
            vec![
                layout::FieldSlot::Single(stone),
                layout::FieldSlot::Single(PreviewCard::new((BONESPLITTER.definition)()).build()),
            ]
        );
    }

    #[test]
    fn a_land_that_is_a_creature_now_stands_with_the_creatures() {
        let layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        let definition = (FOREST.definition)();
        let mut characteristics = cards::Characteristics::from_printed(&definition, true);
        characteristics.types.push(cards::CardType::Creature);
        characteristics.power_toughness = Some(cards::PowerToughness {
            power: 0,
            toughness: 0,
        });
        let land_creature = CardSnapshot::from_engine(
            bevy::prelude::Entity::PLACEHOLDER,
            Some(definition),
            characteristics.power_toughness,
            Some(Box::new(characteristics)),
            None,
            None,
            CardVisibility::Front,
            false,
            false,
        );
        assert!(land_creature.is_creature() && land_creature.is_land());

        let rows = rows(&layout, &[land_creature]);
        assert_eq!(rows.len(), 1);
        let (only_row, _) = &rows[0];
        assert_eq!(*only_row, layout::FieldRow::Creatures);
    }

    #[test]
    fn portrait_other_cards_stand_in_the_right_group() {
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let layout = layout::BoardLayout::from_viewport(800.0, 1280.0);
        let bears =
            testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedGrizzlyBears);
        let bolt = cards::instant(
            "Lightning Bolt",
            cards::Mana::default().plus(cards::ManaSymbol::Red).expect("red mana cost"),
        );
        let other = PreviewCard::new(bolt).build();

        let rows = rows(&layout, &[other.clone(), bears.clone(), forest()]);

        assert_eq!(rows.len(), 3);
        let (creatures, creature_slots) = rows.first().expect("creatures row");
        assert_eq!(*creatures, layout::FieldRow::Creatures);
        assert_eq!(creature_slots, &vec![layout::FieldSlot::Single(bears)]);
        let other_row =
            rows.iter().find(|(row, _)| *row == layout::FieldRow::Other).expect("other row");
        assert_eq!(other_row.1, vec![layout::FieldSlot::Single(other)]);
        assert!(other_row.1.iter().all(|slot| matches!(slot, layout::FieldSlot::Single(_))));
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
        let forest =
            || testing::card_snapshot_for_preview(testing::CardPreviewState::UntappedForest);
        let mut layout = layout::BoardLayout::from_viewport(1280.0, 800.0);
        layout.group_identical_lands = false;
        let battlefield: Vec<CardSnapshot> = (0..5).map(|_| forest()).collect();

        let rows = super::rows(&layout, &battlefield);

        let (_, slots) = rows.first().expect("lands row");
        assert_eq!(slots.len(), 5);
        assert!(slots.iter().all(|slot| matches!(slot, layout::FieldSlot::Single(_))));
    }
}

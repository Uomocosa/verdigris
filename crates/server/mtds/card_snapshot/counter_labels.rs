use crate::{CardSnapshot, CounterSnapshot};

pub fn counter_labels(card: &CardSnapshot) -> Vec<CounterSnapshot> {
    let mut labels: Vec<CounterSnapshot> = card
        .counters
        .iter()
        .map(|(kind, amount)| CounterSnapshot {
            label: CardSnapshot::counter_label(kind),
            amount: *amount,
        })
        .collect();
    labels.sort_by(|left, right| left.label.cmp(&right.label));
    labels
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::PLUS_ONE_PLUS_ONE;
    use verdigris_rule_engine::testing::GRIZZLY_BEARS;

    use bevy::prelude::Entity;
    use verdigris_rule_engine::counters;

    use crate::{CardSnapshot, CardVisibility};

    use super::counter_labels;

    #[test]
    fn test_usage() {
        let mut held = counters::Counters::default();
        held.add(PLUS_ONE_PLUS_ONE, 3);
        let card = CardSnapshot::from_engine(
            Entity::PLACEHOLDER,
            Some((GRIZZLY_BEARS.definition)()),
            None,
            None,
            None,
            Some(&held),
            CardVisibility::Front,
            false,
            false,
        );
        let labels = counter_labels(&card);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].label, "+1/+1");
        assert_eq!(labels[0].amount, 3);
    }
}

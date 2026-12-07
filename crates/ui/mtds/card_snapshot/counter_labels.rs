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

    use crate::testing::PreviewCard;

    use super::counter_labels;

    #[test]
    fn test_usage() {
        let card = PreviewCard::new((GRIZZLY_BEARS.definition)())
            .with_counter(PLUS_ONE_PLUS_ONE, 3)
            .build();
        let labels = counter_labels(&card);
        assert_eq!(labels.len(), 1);
        assert_eq!(labels[0].label, "+1/+1");
        assert_eq!(labels[0].amount, 3);
    }
}

use crate::terms;

pub fn counters(
    kind: terms::CounterId,
    amount: impl Into<terms::Amount>,
) -> terms::CounterTemplate {
    terms::CounterTemplate {
        kind,
        amount: amount.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::terms;

    use super::counters;

    #[test]
    fn test_usage() {
        let template = counters(MINUS_ONE_MINUS_ONE, 1);
        assert_eq!(template.kind, MINUS_ONE_MINUS_ONE);
        assert_eq!(template.amount, terms::Amount::Fixed(1));
    }
}

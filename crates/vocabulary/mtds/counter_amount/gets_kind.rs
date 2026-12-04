use crate::terms;

pub const fn gets_kind(counter_amount: terms::CounterAmount) -> terms::EffectKind {
    terms::EffectKind::PutCounters {
        kind: counter_amount.kind,
        amount: terms::Amount::Fixed(counter_amount.count),
    }
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::gets_kind;

    #[test]
    fn test_usage() {
        let amount = terms::CounterAmount {
            count: 3,
            kind: terms::CounterId("poison"),
        };
        assert_eq!(
            gets_kind(amount),
            terms::EffectKind::PutCounters {
                kind: terms::CounterId("poison"),
                amount: terms::Amount::Fixed(3),
            }
        );
    }
}

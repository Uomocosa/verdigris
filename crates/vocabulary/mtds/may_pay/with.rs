use crate::events;
use crate::terms;

pub const fn with(this: terms::MayPay, part: terms::CastCostPart) -> terms::Modification {
    terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::Cast>(),
        change: terms::Change::MayPay {
            symbol: this.symbol,
            with: part,
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::events;
    use crate::terms;

    use super::with;

    #[test]
    fn test_usage() {
        let modification = THIS
            .may_pay(terms::PaidSymbol::Generic)
            .with(terms::CastCostPart::exile_from_graveyard(1));
        assert_eq!(
            modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::MayPay {
                    symbol: terms::PaidSymbol::Generic,
                    with: terms::CastCostPart::exile_from_graveyard(1),
                },
            })
        );
        let _ = with;
    }
}

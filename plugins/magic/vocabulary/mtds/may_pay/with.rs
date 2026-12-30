use crate::events;
use crate::logic;
use crate::terms;

pub fn with(this: terms::MayPay, part: impl Into<logic::Cost>) -> terms::Modification {
    let part = part.into();
    let part = match (part.mana, part.parts.as_slice()) {
        (mana, [only]) if mana == logic::Mana::default() => only.clone(),
        _ => logic::Cost::unpayable_part(),
    };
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
    use crate::card_text::{creature, one, tap};
    use crate::events;
    use crate::terms;

    #[test]
    fn test_usage() {
        use crate::cost;
        use crate::logic;

        let modification = THIS.may_pay(terms::PaidSymbol::Generic).with(tap(one(creature())));
        assert_eq!(
            modification,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::MayPay {
                    symbol: terms::PaidSymbol::Generic,
                    with: terms::CostPart::tap_exactly(1, creature()),
                },
            })
        );
        let unpayable = THIS.may_pay(terms::PaidSymbol::Generic).with(cost![1]);
        assert_eq!(
            unpayable,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Cast>(),
                change: terms::Change::MayPay {
                    symbol: terms::PaidSymbol::Generic,
                    with: logic::Cost::not_a_cost().parts[0].clone(),
                },
            }),
            "118.3: something that can’t be a cost can’t be paid with"
        );
    }
}

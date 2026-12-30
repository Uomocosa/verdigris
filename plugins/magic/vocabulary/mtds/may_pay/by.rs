use crate::logic;
use crate::terms;

pub fn by(this: terms::MayPay, payer: impl Into<logic::Filter>) -> terms::Modification {
    terms::Modification::MayPayBy {
        symbol: this.symbol,
        payer: payer.into(),
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text::another_player;
    use crate::terms;

    #[test]
    fn test_usage() {
        let modification = THIS.may_pay(terms::PaidSymbol::Generic).by(another_player());
        assert_eq!(
            modification,
            terms::Modification::MayPayBy {
                symbol: terms::PaidSymbol::Generic,
                payer: another_player(),
            },
            "702.132a: the chosen player may pay the generic mana"
        );
    }
}

use crate::logic;
use crate::terms;

pub fn may_pay_generic_by(definition: &logic::CardDefinition) -> Option<logic::Filter> {
    definition
        .keywords()
        .flat_map(|keyword| keyword.abilities())
        .filter_map(|modification| match modification {
            terms::Modification::MayPayBy {
                symbol: terms::PaidSymbol::Generic,
                payer,
            } => Some(payer),
            _ => None,
        })
        .reduce(|both, payer| both & payer)
}

#[cfg(test)]
mod tests {
    use crate::card_text::another_player;
    use crate::keywords;
    use crate::logic;

    use super::may_pay_generic_by;

    #[test]
    fn test_usage() {
        let plain =
            logic::CardDefinition::from_enchantment("Charging Binox", logic::Mana::default());
        assert_eq!(
            may_pay_generic_by(&plain),
            None,
            "no assist: nobody else may pay"
        );

        let assisted = plain.keyword(keywords::assist());
        assert_eq!(
            may_pay_generic_by(&assisted),
            Some(another_player()),
            "702.132a: the caster may choose another player to pay the generic mana"
        );

        let twice = assisted.keyword(keywords::assist());
        assert_eq!(
            may_pay_generic_by(&twice),
            Some(another_player() & another_player()),
            "two instances: the payer must match both"
        );
    }
}

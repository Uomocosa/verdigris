use crate::logic;
use crate::terms;

pub fn is_not_a(_: terms::This, card_type: terms::CardType) -> terms::Continuous {
    terms::Continuous::new(
        &terms::All(logic::Filter::source()),
        terms::Modification::Characteristic(terms::Layered::LoseTypes(vec![card_type])),
    )
}

#[cfg(test)]
mod tests {
    use crate::CREATURE;
    use crate::THIS;
    use crate::logic;
    use crate::terms;

    use super::is_not_a;

    #[test]
    fn test_usage() {
        let continuous = is_not_a(THIS, CREATURE);
        assert_eq!(continuous.filter, logic::Filter::source());
        assert_eq!(
            continuous.modification,
            terms::Modification::Characteristic(terms::Layered::LoseTypes(vec![CREATURE])),
            "702.176a: it's not a creature"
        );
    }
}

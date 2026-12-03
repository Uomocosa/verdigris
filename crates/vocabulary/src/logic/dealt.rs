/// Builds the ability that deals a damage filter's damage.
pub trait Dealt {
    type Builder;

    #[must_use]
    fn build(self) -> Self::Builder;
}

#[cfg(test)]
mod tests {
    use crate::logic::dealt::Dealt;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            terms::rule_damage::Damage(terms::Amount::Fixed(3)).build(),
            terms::effect_deals_damage::DealsDamage::from(terms::Amount::Fixed(3))
        );
    }
}

use crate::logic;
use crate::terms;

/// Supplies the rule id and default limit for a card-text quantity.
pub trait ValueRule: 'static {
    const ID: terms::RuleId;
    fn default() -> logic::Limit;
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::logic::value_rule::ValueRule;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(
            terms::MaximumHandSize::ID,
            terms::RuleId("402.2/maximum-hand-size")
        );
        assert_eq!(terms::MaximumHandSize::default(), logic::Limit::At(7));
        assert_eq!(terms::LandPlays::ID, terms::RuleId("305.2/land-plays"));
        assert_eq!(terms::LandPlays::default(), logic::Limit::At(1));
        assert_eq!(
            terms::DrawsPerTurn::ID,
            terms::RuleId("121.2b/draws-per-turn")
        );
        assert_eq!(terms::DrawsPerTurn::default(), logic::Limit::NoMaximum);
    }
}

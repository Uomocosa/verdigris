use crate::rules;

pub trait ValueRule: 'static {
    const ID: rules::RuleId;
    fn default() -> rules::Limit;
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::rules::traits::value_rule::ValueRule;

    #[test]
    fn test_usage() {
        assert_eq!(
            rules::MaximumHandSize::ID,
            rules::RuleId("402.2/maximum-hand-size")
        );
        assert_eq!(rules::MaximumHandSize::default(), rules::Limit::At(7));
        assert_eq!(rules::LandPlays::ID, rules::RuleId("305.2/land-plays"));
        assert_eq!(rules::LandPlays::default(), rules::Limit::At(1));
        assert_eq!(
            rules::DrawsPerTurn::ID,
            rules::RuleId("121.2b/draws-per-turn")
        );
        assert_eq!(rules::DrawsPerTurn::default(), rules::Limit::NoMaximum);
    }
}

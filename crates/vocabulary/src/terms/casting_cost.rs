use crate::terms;

/// A casting cost an ability grants (118.8, 118.9).
///
/// “You may [action] rather than pay [this object’s] mana cost” (an alternative cost) or a
/// cost paid at the same time as the mana cost (an additional cost). The cost data is the
/// existing `AlternativeCost` / `AdditionalCost` whole (origin zone, parts, condition, when,
/// repeatable); the keyword that grants it stamps its own id onto the cost in
/// `Keyword::abilities`.
///
/// # Notes
///
/// This is the payload of `Modification::CastingCost`, carried as an ability of the object
/// (printed or granted, 613.1f) rather than as keyword data on the printed definition, so a
/// cost keyword granted by another effect is read by the casting rules (601.2b, 601.2f).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CastingCost {
    Alternative(Box<terms::AlternativeCost>),
    Additional(Box<terms::AdditionalCost>),
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::CastingCost;

    #[test]
    fn test_usage() {
        let alternative = CastingCost::Alternative(Box::new(terms::AlternativeCost::mana_only(
            terms::KeywordId("702.76a/prowl"),
            logic::Cost::default(),
            terms::ZoneName::Hand,
        )));
        assert_eq!(
            alternative,
            CastingCost::Alternative(Box::new(terms::AlternativeCost::mana_only(
                terms::KeywordId("702.76a/prowl"),
                logic::Cost::default(),
                terms::ZoneName::Hand,
            )))
        );
        let additional = CastingCost::Additional(Box::new(terms::AdditionalCost::optional(
            terms::KeywordId("702.33a/kicker"),
            logic::Cost::default(),
        )));
        assert!(matches!(additional, CastingCost::Additional(_)));
    }
}

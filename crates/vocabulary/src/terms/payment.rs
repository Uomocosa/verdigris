use crate::terms;

/// How a spell cast during resolution is paid for: without paying its mana cost, or
/// instead paying an alternative cost.
///
/// 118.9. Some spells have alternative costs. An alternative cost is a cost listed in a spell’s
/// text, or applied to it from another effect, that its controller may pay rather than paying the
/// spell’s mana cost. Alternative costs are usually phrased, “You may [action] rather than pay
/// [this object’s] mana cost,” or “You may cast [this object] without paying its mana cost.”
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Payment {
    WithoutPayingManaCost,
    Instead(Box<terms::ActionCost>),
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;

    use super::Payment;

    #[test]
    fn test_usage() {
        assert_eq!(
            Payment::WithoutPayingManaCost,
            Payment::WithoutPayingManaCost
        );
        assert_eq!(
            Payment::Instead(Box::new(terms::ActionCost::mana_only(
                terms::KeywordId("702.35a/madness"),
                cost![R],
                terms::ZoneName::Hand,
            ))),
            Payment::Instead(Box::new(terms::ActionCost::mana_only(
                terms::KeywordId("702.35a/madness"),
                cost![R],
                terms::ZoneName::Hand,
            )))
        );
    }
}

/// When an additional cost is announced and paid as its spell is cast (601.2b, 702.42a,
/// 702.120a).
///
/// 702.42a Entwine is a static ability of modal spells (see rule 700.2) that functions while the
/// spell is on the stack. “Entwine [cost]” means “You may choose all modes of this spell instead
/// of just the number specified. If you do, you pay an additional [cost].” Using the entwine
/// ability follows the rules for choosing modes and paying additional costs in rules 601.2b and
/// 601.2f–h.
///
/// 702.120a Escalate is a static ability of modal spells (see rule 700.2) that functions while the
/// spell with escalate is on the stack. “Escalate [cost]” means “For each mode you choose beyond
/// the first as you cast this spell, you pay an additional [cost].” Paying a spell’s escalate
/// cost follows the rules for paying additional costs in rules 601.2f–h.
///
/// 702.172a Spree is a static ability found on some modal spells (see rule 700.2) that applies
/// while the spell on the stack. Spree means “Choose one or more modes. As an additional cost to
/// cast this spell, pay the costs associated with those modes.”
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum AdditionalCostWhen {
    /// Announced as the spell is cast, whether or not any cost is paid (601.2b: “the player
    /// announces their intentions to pay any or all of those costs”): kicker (702.33a), bargain
    /// (702.166a) and the other announced additional costs.
    Announced,
    /// Paid only when the player chooses all modes instead of just the number specified
    /// (702.42a entwine): choosing all modes is the announcement, so no second question is
    /// asked.
    ToChooseAllModes,
    /// Paid once for each mode chosen beyond the first (702.120a escalate): charged
    /// `chosen.len() - 1` times, mana and parts repeated.
    ForEachModeBeyondFirst,
    /// Paid when the one mode whose cost it is is chosen (700.2h spree, 702.172a): charged once,
    /// for that mode only, from `terms::Modes::mode_costs` at the same index.
    ForChosenMode,
}

#[cfg(test)]
mod tests {
    use super::AdditionalCostWhen;

    #[test]
    fn test_usage() {
        assert_eq!(AdditionalCostWhen::Announced, AdditionalCostWhen::Announced);
        assert_ne!(
            AdditionalCostWhen::ToChooseAllModes,
            AdditionalCostWhen::Announced
        );
        assert_ne!(
            AdditionalCostWhen::ForEachModeBeyondFirst,
            AdditionalCostWhen::ToChooseAllModes
        );
        assert_ne!(
            AdditionalCostWhen::ForChosenMode,
            AdditionalCostWhen::ForEachModeBeyondFirst
        );
    }
}

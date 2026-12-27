use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// “As an additional cost to cast this spell, you may [cost]” (118.8, 702.78a).
///
/// An additional casting cost, written as an ability of the spell. Built by
/// `additional_cost(ID).may(pay(mana))`, `.may(sacrifice(one(..)))` or
/// `.may(tap(..))`; the cost is announced as the spell is cast
/// (601.2b, `AdditionalCostWhen::Announced`). `.any_number_of_times()` marks it
/// repeatable (702.157a squad). The id is the keyword's own, named by the builder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Additional {
    pub(crate) id: terms::KeywordId,
    pub(crate) mana: logic::Cost,
    pub(crate) parts: Vec<terms::CastCostPart>,
    /// The zone the spell must be cast from for this cost to apply (`None`: any zone).
    /// Set by `THIS.may_be_cast_from(zone).with(..)` (702.81a, 702.133a).
    pub(crate) from: Option<terms::ZoneName>,
    pub(crate) when: terms::AdditionalCostWhen,
    pub(crate) repeatable: bool,
}

#[atomic_delegates]
impl Additional {
    pub(crate) fn build(self) -> terms::Modification {}

    /// “you may [cost]”: the mana and non-mana parts of the cost (118.8).
    #[must_use]
    pub fn may(self, paid: impl Into<logic::CostExpr>) -> Self {}

    /// “for each chosen mode” (702.172a, 702.183a): each chosen mode’s own cost is
    /// paid, never put to the caster as a separate `MAY`.
    #[must_use]
    pub fn for_chosen_modes(self) -> Self {}

    /// “for each mode beyond the first” (702.120a): the cost is paid once per mode
    /// chosen beyond the first, never put to the caster as a separate `MAY`.
    #[must_use]
    pub fn for_each_mode_beyond_first(self) -> Self {}

    /// “you may choose all modes” (702.42a): the cost is paid when all modes are
    /// chosen instead of just the number specified, never put to the caster as a
    /// separate `MAY`.
    #[must_use]
    pub fn to_choose_all_modes(self) -> Self {}
}

impl Additional {
    /// “any number of times” (702.157a): the caster is asked again after each payment.
    #[must_use]
    pub const fn any_number_of_times(mut self) -> Self {
        self.repeatable = true;
        self
    }
}

impl From<Additional> for terms::Modification {
    fn from(cost: Additional) -> Self {
        cost.build()
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::additional_cost;
    use crate::card_text::pay;
    use crate::cost;
    use crate::logic;
    use crate::terms;

    use super::Additional;

    #[test]
    fn test_usage() {
        let cost: terms::Modification =
            additional_cost(terms::KeywordId("test/additional")).may(pay(cost![1, U])).into();
        assert!(matches!(
            cost,
            terms::Modification::CastingCost(ref cost)
                if matches!(&**cost, terms::CastingCost::Additional(additional)
                    if additional.id == terms::KeywordId("test/additional")
                        && additional.mana == cost![1, U])
        ));
        let builder = Additional {
            id: terms::KeywordId("test/additional"),
            mana: logic::Cost::default(),
            parts: Vec::new(),
            from: None,
            when: terms::AdditionalCostWhen::Announced,
            repeatable: false,
        };
        assert!(builder.any_number_of_times().repeatable);
    }
}

use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

/// What a player may pay as an additional casting cost (118.8).
///
/// A `pay` or `sacrifice` effect, or a cast-cost part with no effect shape of its own
/// (702.78a conspire's tap). An effect of any other kind pays nothing, as `RatherThan`
/// reads a non-`Pay` effect.
pub trait PaidAsAdditionalCost {
    fn paid_as_additional_cost(self) -> (logic::Cost, Vec<terms::CastCostPart>);
}

impl PaidAsAdditionalCost for logic::Effect {
    fn paid_as_additional_cost(self) -> (logic::Cost, Vec<terms::CastCostPart>) {
        match self.kind {
            terms::EffectKind::Pay(scaled) => (scaled.cost, Vec::new()),
            terms::EffectKind::Sacrifice {
                count: terms::Amount::Fixed(count),
                filter,
            } => (
                logic::Cost::default(),
                vec![terms::CastCostPart::Sacrifice { count, filter }],
            ),
            _ => (logic::Cost::default(), Vec::new()),
        }
    }
}

impl PaidAsAdditionalCost for terms::CastCostPart {
    fn paid_as_additional_cost(self) -> (logic::Cost, Vec<terms::CastCostPart>) {
        (logic::Cost::default(), vec![self])
    }
}

/// “As an additional cost to cast this spell, you may [cost]” (118.8, 702.78a).
///
/// An additional casting cost, written as an ability of the spell. Built by
/// `additional_cost(ID).may(pay(mana))`, `.may(sacrifice(one(..)))` or
/// `.may(CastCostPart::tap_exactly(..))`; the cost is announced as the spell is cast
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
    pub(crate) repeatable: bool,
}

#[atomic_delegates]
impl Additional {
    pub(crate) fn build(self) -> terms::Modification {}

    /// “you may [cost]”: the mana and non-mana parts of the cost (118.8).
    #[must_use]
    pub fn may(self, paid: impl PaidAsAdditionalCost) -> Self {}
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
            repeatable: false,
        };
        assert!(builder.any_number_of_times().repeatable);
    }
}

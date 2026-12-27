use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// “cast that card “prototyped”” (702.160a), built by
/// `cast_prototyped(THIS).using(cost, power_toughness)` under `YOU.may(..)`.
///
/// Prototype is not an alternative cost (718.3: “the player chooses whether they
/// cast the card normally or cast it as a prototyped spell”); the data rides the
/// existing alternative-cost carrier with `form: CastFormKind::Prototype`, which
/// `CastForm::for_alternative_cost` reads, and the enclosing keyword stamps its
/// own id onto it (`Keyword::abilities`). The alternative power/toughness said
/// by `.using(..)` are the keyword's parameters, read back by
/// `CardDefinition::prototype_abilities` for the considered definition
/// (718.3a–b); they are not part of the cost carried here.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CastPrototyped {
    pub cost: logic::Cost,
    pub power_toughness: Option<terms::PowerToughness>,
}

impl CastPrototyped {
    /// “… using [the alternative set of] power, toughness, and mana cost”
    /// (702.160a, 718.3a–b): the inset mana cost and power/toughness.
    #[must_use]
    pub const fn using(
        mut self,
        cost: logic::Cost,
        power_toughness: terms::PowerToughness,
    ) -> Self {
        self.cost = cost;
        self.power_toughness = Some(power_toughness);
        self
    }
}

#[atomic_delegates]
impl CastPrototyped {
    /// The alternative-cost carrier this cast pays (form `Prototype`, from hand),
    /// with an empty keyword id: the enclosing keyword stamps its own onto it.
    #[must_use]
    pub fn build(&self) -> terms::Modification {}
}

#[rustfmt::skip]
impl logic::May for CastPrototyped {
    type Output = terms::Modification;

    fn may_by(self, _who: logic::You) -> Self::Output {
        self.build()
    }
}

impl From<CastPrototyped> for terms::Modification {
    fn from(prototyped: CastPrototyped) -> Self {
        prototyped.build()
    }
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::pt;
    use crate::terms;
    use crate::{THIS, YOU};

    use crate::card_text::cast_prototyped;

    #[test]
    fn test_usage() {
        let builder = cast_prototyped(THIS).using(cost![3, G, G], pt!(3, 5));
        assert_eq!(builder.cost, cost![3, G, G]);
        assert_eq!(
            builder.power_toughness,
            Some(pt!(3, 5)),
            "702.160a: using(..) says the alternative power/toughness"
        );
        let expected = terms::AlternativeCost {
            form: terms::CastFormKind::Prototype,
            ..terms::AlternativeCost::mana_only(
                terms::KeywordId(""),
                cost![3, G, G],
                terms::ZoneName::Hand,
            )
        };
        assert_eq!(
            YOU.may(cast_prototyped(THIS).using(cost![3, G, G], pt!(3, 5))),
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                expected.clone()
            )))),
            "718.3: cast prototyped chooses the alternative set, not rather than the mana cost"
        );
        assert_eq!(
            terms::Modification::from(builder),
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                expected
            ))))
        );
    }
}

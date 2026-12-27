use atomic_delegate_macros::atomic_delegates;

use crate::events;
use crate::logic;
use crate::terms;

/// A permission to cast the spell from a zone other than its hand.
///
/// “You may cast this card from your graveyard” is a waiver on `events::cast::NOT_IN_HAND` while
/// the spell is in its caster's `zone`. Built by `THIS.may_be_cast_from(zone)`; `.if_(condition)`
/// adds the condition the spell must also meet (flashback: an instant or sorcery spell).
/// `.with(cost)` also grants that additional cost, tied to the zone: casting
/// from the zone pays it as an additional cost (702.81a retrace, 702.133a jump-start), and a
/// cast from any other zone is not offered it. `.by(cost)` instead makes the cost itself the
/// permission (118.9: “… by paying [cost] rather than paying its mana cost”): it emits only the
/// alternative cost, from this zone and under this permission's condition (flashback,
/// escape), and no waiver — a cast for the mana cost from the zone is not allowed by it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayCastFrom {
    pub(crate) zone: terms::OwnedZoneName,
    pub(crate) when: Option<logic::Condition>,
}

impl MayCastFrom {
    /// Permit the cast from the zone only when the spell also meets the condition.
    #[must_use]
    pub fn if_(mut self, condition: logic::Condition) -> Self {
        self.when = Some(condition);
        self
    }
}

#[atomic_delegates]
impl MayCastFrom {
    /// “… by discarding a land card as an additional cost to cast it” (702.81a): the
    /// permission to cast from the zone, and the additional cost tied to that zone. The
    /// cost's id is empty here; the enclosing keyword stamps its own onto it
    /// (`Keyword::abilities`), as it does a `RatherThan` cost.
    #[must_use]
    pub fn with(self, paid: impl Into<logic::CostExpr>) -> Vec<terms::Modification> {}

    /// “You may cast this card from [zone] by paying [cost] rather than paying its mana cost”
    /// (702.34a, 702.138a): the alternative cost is the permission, so only it is emitted —
    /// from this zone, under this permission's condition and any condition on the cost. The
    /// cost's id is empty here; the enclosing keyword stamps its own onto it
    /// (`Keyword::abilities`), as it does a `RatherThan` cost.
    #[must_use]
    pub fn by(self, cost: logic::RatherThan) -> terms::Modification {}
}

impl MayCastFrom {
    pub(crate) fn build(self) -> terms::Modification {
        let from_zone = events::Cast::SPELL.is_in(self.zone.of(events::Cast::CASTER));
        let when = match self.when {
            Some(when) => from_zone & when,
            None => from_zone,
        };
        terms::Modification::Rule(terms::RuleChange {
            target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
            change: terms::Change::Allow {
                holder: events::Cast::SPELL.into(),
                when,
            },
        })
    }
}

impl From<MayCastFrom> for terms::Modification {
    fn from(permission: MayCastFrom) -> Self {
        permission.build()
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::LAND;
    use crate::THIS;
    use crate::card_text::{card_type, discard, one, pay};
    use crate::cost;
    use crate::events;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;

    #[test]
    fn test_usage() {
        let plain: terms::Modification = THIS.may_be_cast_from(GRAVEYARD).into();
        let from_zone = events::Cast::SPELL.is_in(GRAVEYARD.of(events::Cast::CASTER));
        assert_eq!(
            plain,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Cast::SPELL.into(),
                    when: from_zone.clone(),
                },
            })
        );
        let conditional: terms::Modification =
            THIS.may_be_cast_from(GRAVEYARD).if_(logic::Condition::True).into();
        assert_eq!(
            conditional,
            terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
                change: terms::Change::Allow {
                    holder: events::Cast::SPELL.into(),
                    when: from_zone & logic::Condition::True,
                },
            })
        );
        let with_cost = THIS.may_be_cast_from(GRAVEYARD).with(discard(one(card_type(LAND))));
        assert_eq!(with_cost[0], plain);
        assert_eq!(
            with_cost[1],
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Additional(Box::new(
                terms::AdditionalCost {
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: logic::Cost::default(),
                    parts: vec![terms::CastCostPart::discard_land_from_hand(1)],
                    from: Some(terms::ZoneName::Graveyard),
                    when: terms::AdditionalCostWhen::Announced,
                    repeatable: false,
                }
            ))))
        );
        let by_cost = THIS
            .may_be_cast_from(GRAVEYARD)
            .if_(logic::Condition::True)
            .by(pay(cost![2, U]).rather_than(MANA_COST));
        assert_eq!(
            by_cost,
            terms::Modification::CastingCost(Box::new(terms::CastingCost::Alternative(Box::new(
                terms::AlternativeCost {
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: Some(logic::Condition::True),
                    from: terms::ZoneName::Graveyard,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
    }
}

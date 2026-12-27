use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// A permission to cast the spell, from a named zone or from any zone it may
/// ordinarily be cast from.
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
/// `THIS.may_be_cast()` names no zone: it gives no waiver at all (702.162a: “functions in
/// any zone from which the spell may be cast”), and `.by(cost)` casts from the cost's own
/// zone. `.transformed()` / `.converted()` say how the spell is cast (702.146a, 702.162a;
/// 712.8c), carried on the alternative cost; `CastForm::for_alternative_cost` reads it there.
/// `THIS.may_be_cast_as(listed)` (702.37a, 702.168a) likewise names no zone: it says the
/// listed characteristics of the face-down spell (708.2), carried on the alternative cost
/// as `listed`; `.by(cost)` then casts from the cost's own zone.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MayCastFrom {
    pub(crate) zone: Option<terms::OwnedZoneName>,
    pub(crate) when: Option<logic::Condition>,
    pub(crate) form: terms::CastFormKind,
    pub(crate) listed: Option<terms::FaceDownCharacteristics>,
}

impl MayCastFrom {
    /// Permit the cast from the zone only when the spell also meets the condition.
    #[must_use]
    pub fn if_(mut self, condition: logic::Condition) -> Self {
        self.when = Some(condition);
        self
    }

    /// “cast this card transformed” (702.146a): back face up (712.8c).
    #[must_use]
    pub const fn transformed(mut self) -> Self {
        self.form = terms::CastFormKind::Transformed;
        self
    }

    /// “cast this card converted” (702.162a): back face up (712.8c).
    #[must_use]
    pub const fn converted(mut self) -> Self {
        self.form = terms::CastFormKind::Converted;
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

    /// The waiver on `NOT_IN_HAND` for this zone, or `None` when no zone is named:
    /// `may_be_cast()` gives no zone permission, so it builds no modification.
    pub(crate) fn build(self) -> Option<terms::Modification> {}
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
        let plain = THIS.may_be_cast_from(GRAVEYARD).build().unwrap();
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
        let conditional =
            THIS.may_be_cast_from(GRAVEYARD).if_(logic::Condition::True).build().unwrap();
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
                    form: terms::CastFormKind::Alternative,
                    id: terms::KeywordId(""),
                    instance: 0,
                    mana: cost![2, U],
                    parts: Vec::new(),
                    condition: Some(logic::Condition::True),
                    from: terms::ZoneName::Graveyard,
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,
                }
            ))))
        );
        let transformed = THIS
            .may_be_cast_from(GRAVEYARD)
            .transformed()
            .by(pay(cost![2, U]).rather_than(MANA_COST));
        assert!(matches!(
            transformed,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                    if alternative.form == terms::CastFormKind::Transformed
                        && alternative.from == terms::ZoneName::Graveyard)
        ));
        assert_eq!(
            THIS.may_be_cast().build(),
            None,
            "702.162a: may_be_cast() gives no zone permission"
        );
        let face_down =
            THIS.may_be_cast_as(terms::FACE_DOWN_2_2).by(pay(cost![3]).rather_than(MANA_COST));
        assert!(
            matches!(
                face_down,
                terms::Modification::CastingCost(ref casting)
                    if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                        if alternative.form == terms::CastFormKind::FaceDown
                            && alternative.listed == Some(terms::FACE_DOWN_2_2)
                            && alternative.turn_up_cost.is_none()
                            && alternative.from == terms::ZoneName::Hand)
            ),
            "702.37a: may_be_cast_as says the listed characteristics and no zone permission"
        );
        let converted = THIS.may_be_cast().converted().by(pay(cost![2, U]).rather_than(MANA_COST));
        assert!(matches!(
            converted,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                    if alternative.form == terms::CastFormKind::Converted
                        && alternative.from == terms::ZoneName::Hand)
        ));
    }
}

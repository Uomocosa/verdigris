use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// What a player may pay as a cost of casting a spell (118.1, 601.2f).
///
/// A mana payment and any number of non-mana parts, written with the card's own verbs
/// (`pay(..)`, `sacrifice(..)`, `tap(..)`, `discard(1)`) and joined with `&`:
/// the verbs return a `CostOrEffect`, which becomes this where a cost is wanted.
///
/// This is its own type, not an effect: an effect that cannot be a cost does not compile
/// here. A `terms::CastCostPart` also converts into it, for parts that arrive as data
/// (escape's `parts`, 702.138a).
///
/// ```compile_fail
/// use vocabulary::card_text::{additional_cost, draw};
/// use vocabulary::terms;
///
/// let _ = additional_cost(terms::KeywordId("test/draw")).may(draw(1));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct CostExpr {
    pub(crate) mana: logic::Cost,
    pub(crate) parts: Vec<terms::CastCostPart>,
}

impl CostExpr {
    /// A cost no game can pay: the fallback for an action written as a verb
    /// whose form cannot be paid as a cost (a variable count, 118.3).
    #[must_use]
    pub(crate) fn unpayable() -> Self {
        Self {
            mana: logic::Cost::default(),
            parts: vec![terms::CastCostPart::Tap {
                count: u32::MAX,
                minimum: u32::MAX,
                filter: logic::Filter::from_condition(logic::Condition::True),
            }],
        }
    }
}

#[rustfmt::skip]
impl logic::May for CostExpr {
    type Output = Self;

    fn may_by(self, _who: logic::You) -> Self { self }
}

impl From<terms::CastCostPart> for CostExpr {
    fn from(part: terms::CastCostPart) -> Self {
        Self {
            mana: logic::Cost::default(),
            parts: vec![part],
        }
    }
}

#[atomic_delegates]
impl std::ops::BitAnd for CostExpr {
    type Output = Self;

    fn bitand(self, next: Self) -> Self {}
}

#[atomic_delegates]
impl CostExpr {
    /// “You may [cost] rather than pay this spell’s mana cost” (118.9): the cost becomes an
    /// alternative casting cost, finished by `.from(..)`, `.with(..)` or `.if_(..)`.
    #[must_use]
    pub fn rather_than(self, instead_of: terms::ManaCost) -> logic::RatherThan {}
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::LAND;
    use crate::card_text::{card_type, creature, discard, one, pay, sacrifice, tap, up_to};
    use crate::cost;
    use crate::logic;
    use crate::terms;
    use crate::terms::MANA_COST;

    use super::CostExpr;

    #[test]
    fn test_usage() {
        let mana_only: CostExpr = pay(cost![2, U]).into();
        assert_eq!(mana_only.mana, cost![2, U]);
        assert_eq!(mana_only.parts, Vec::<terms::CastCostPart>::new());
        let joined: CostExpr = (pay(cost![5, U]) & sacrifice(one(creature()))).into();
        assert_eq!(joined.mana, cost![5, U]);
        assert_eq!(
            joined.parts,
            vec![terms::CastCostPart::Sacrifice {
                count: 1,
                filter: creature(),
            }]
        );
        let two_mana: CostExpr = (pay(cost![1]) & pay(cost![U])).into();
        assert_eq!(
            two_mana.mana,
            cost![1, U],
            "joined payments add up (601.2f)"
        );
        assert_eq!(
            CostExpr::from(terms::CastCostPart::tap_exactly(1, creature())).parts,
            vec![terms::CastCostPart::tap_exactly(1, creature())]
        );
        assert_eq!(
            CostExpr::from(terms::CastCostPart::exile_from_graveyard(8)).parts,
            vec![terms::CastCostPart::exile_from_graveyard(8)]
        );
        let tapped: CostExpr = tap(one(creature())).into();
        assert_eq!(
            tapped.parts,
            vec![terms::CastCostPart::tap_exactly(1, creature())]
        );
        let tapped_two: CostExpr = tap(terms::Amount::Fixed(2) * creature()).into();
        assert_eq!(
            tapped_two.parts,
            vec![terms::CastCostPart::tap_exactly(2, creature())]
        );
        let tapped_up_to: CostExpr = tap(up_to(1, creature())).into();
        assert_eq!(
            tapped_up_to.parts,
            vec![terms::CastCostPart::tap_up_to(1, creature())]
        );
        let discarded: CostExpr = discard(1).into();
        assert_eq!(
            discarded.parts,
            vec![terms::CastCostPart::discard_from_hand(1)]
        );
        let discarded_land: CostExpr = discard(one(card_type(LAND))).into();
        assert_eq!(
            discarded_land.parts,
            vec![terms::CastCostPart::discard_land_from_hand(1)]
        );
        let _ = GRAVEYARD;
        let alternative: terms::Modification =
            (pay(cost![5, U]) & sacrifice(one(creature()))).rather_than(MANA_COST).into();
        assert!(matches!(
            alternative,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(cost)
                    if cost.mana == cost![5, U] && cost.parts.len() == 1)
        ));
        let _ = logic::Cost::default();
    }
}

use atomic_delegate_macros::atomic_delegates;

use crate::logic;
use crate::terms;

/// “You may turn this permanent face up by paying [cost]” (702.37e, 702.168d), built by
/// `THIS.may_be_turned_face_up().by(pay(cost))`.
///
/// Turning face up is a special action (116.2b), not a cast and not an activated ability:
/// the cost rides the existing alternative-cost carrier as its turn-up half
/// (`AlternativeCost::turn_up_cost`, form `FaceDown`, from the battlefield), with an empty
/// keyword id the enclosing keyword stamps onto it (`Keyword::abilities`), as it does a
/// cast cost. `CardDefinition::face_down_abilities` merges the cast and turn-up halves of
/// one keyword instance into the one `FaceDownAbility` the turn-face-up rules read; the
/// cast readers skip a cost carrying `turn_up_cost`, so it is never offered as a cast cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MayBeTurnedFaceUp {}

#[atomic_delegates]
impl MayBeTurnedFaceUp {
    /// “… by paying [cost]” (702.37e): the turn-up cost, paid any time its controller has
    /// priority. The cost's id is empty here; the enclosing keyword stamps its own onto it.
    #[must_use]
    pub fn by(self, cost: impl Into<logic::CostExpr>) -> terms::Modification {}
}

#[cfg(test)]
mod tests {
    use crate::cost;
    use crate::terms;
    use crate::{THIS, card_text::pay};

    use super::MayBeTurnedFaceUp;

    #[test]
    fn test_usage() {
        let turned = THIS.may_be_turned_face_up().by(pay(cost![2]));
        assert!(matches!(
            turned,
            terms::Modification::CastingCost(ref casting)
                if matches!(&**casting, terms::CastingCost::Alternative(alternative)
                    if alternative.form == terms::CastFormKind::FaceDown
                        && alternative.turn_up_cost == Some(cost![2])
                        && alternative.listed.is_none()
                        && alternative.from == terms::ZoneName::Battlefield)
        ));
        assert_eq!(
            MayBeTurnedFaceUp {},
            THIS.may_be_turned_face_up(),
            "702.37e"
        );
    }
}

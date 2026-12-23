use crate::prelude::*;

/// 702.140a
///
/// Mutate appears on some creature cards. It represents a static ability that functions while the
/// spell with mutate is on the stack. “Mutate [cost]” means “You may pay [cost] rather than pay
/// this spell’s mana cost. If you do, it becomes a mutating creature spell and targets a
/// non-Human creature with the same owner as this spell.” Casting a spell using its mutate
/// ability follows the rules for paying alternative costs (see 601.2b and 601.2f–h).
///
/// # See also
///
/// 702.140b As a mutating creature spell begins resolving, if its target is illegal, it ceases to
/// be a mutating creature spell and continues resolving as a creature spell and will be put onto
/// the battlefield under the control of the spell’s controller.
///
/// 702.140c As a mutating creature spell resolves, if its target is legal, it doesn’t enter the
/// battlefield. Rather, it merges with the target creature and becomes one object represented by
/// more than one card or token (see rule 729, “Merging with Permanents”). The spell’s controller
/// chooses whether the spell is put on top of the creature or on the bottom. The resulting
/// permanent is a mutated permanent.
///
/// 702.140d An ability that triggers whenever a creature mutates triggers when a spell merges
/// with a creature as a result of a resolving mutating creature spell.
///
/// 702.140e A mutated permanent has all abilities of each card and token that represents it. Its
/// other characteristics are derived from the topmost card or token.
///
/// 702.140f Any effect that refers to or modifies the mutating creature spell refers to or
/// modifies the mutated permanent it merges with as it resolves.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost` from the hand): its mana part
/// locks in at 601.2f like any mana cost. Casting for the mutate cost is
/// `CastForm::Mutating` (702.140a), whose considered definition gains the mutate target; the
/// merge itself is performed in `r729_2_merge` (729.2), and a mutating spell whose target is
/// illegal ceases to be mutating and enters as a creature in `r608_3a_permanent_enters`
/// (702.140b, 608.3b).
///
/// The mutate target is “a non-Human creature with the same owner as this spell”; the considered
/// definition writes the owner as `owned_by(You)`, the spell's controller, who is the owner of a
/// card cast from hand in ordinary play. A spell whose controller is not its owner (a copy, or a
/// card cast by another player) would name the wrong owner; no pool card reaches that.
#[must_use]
pub fn mutate(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        |_alternative_cost| Vec::new(),
    )
}

pub const ID: terms::KeywordId = terms::KeywordId("702.140a/mutate");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::mutate;

    #[test]
    fn test_usage() {
        let cost = logic::Cost {
            generic: 1,
            green: 2,
            ..logic::Cost::default()
        };
        let keyword = mutate(cost);
        assert_eq!(keyword.id, terms::KeywordId("702.140a/mutate"));
        assert_eq!(
            keyword.params::<terms::AlternativeCost>().map(|cost| cost.mana),
            Some(cost),
            "702.140a: mutate [cost] is paid rather than the mana cost"
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
}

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
/// The cost is an ability of the spell
/// (`YOU.may(pay(mana)).rather_than(MANA_COST).mutating().targets(..)`,
/// from the hand): its mana part locks in at 601.2f like any mana cost. Casting for
/// the mutate cost is `CastForm::Mutating` (702.140a): the keyword says the form on
/// its cost and writes the target it requires on that cost
/// (`AlternativeCost::target`, 601.2c), so no reader borrows an enchant ability for
/// it and `cast_form.rs` compares no keyword id. The considered definition is the
/// printed card (a mutating spell's types do not change); the target readers
/// (601.2c, 601.2e, 608.3a's merge, 707.10's copies) take the target from the cost.
/// The merge itself is performed in `r729_2_merge` (729.2), and a mutating spell
/// whose target is illegal ceases to be mutating and enters as a creature in
/// `r608_3a_permanent_enters` (702.140b, 608.3b).
///
/// The mutate target is “a non-Human creature with the same owner as this spell”:
/// `same_owner_as(THIS)` asks for the spell's owner (108.3), not its controller as
/// `owned_by(You)` did, so a copy (707.10: “A copy of a spell is owned by the player
/// under whose control it was put on the stack”) targets that player's creatures.
/// No card in the pool copies a mutating spell today (the copiers that copy the
/// spell that has them — storm, demonstrate, replicate — are on no mutate card, and
/// every copy-target-spell card copies only an instant or sorcery spell), so the
/// 707.10c new-targets choice for a mutating copy is wired through the carried cost
/// but has no `MockGame` test yet.
#[keyword(ID)]
pub fn mutate(mana: logic::Cost) -> logic::Keyword {
    YOU.may(pay(mana))
        .rather_than(MANA_COST)
        .mutating()
        .targets(creature() & !subtype(HUMAN) & same_owner_as(THIS))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.140a/mutate");

#[cfg(test)]
mod tests {
    use crate::HUMAN;
    use crate::THIS;
    use crate::card_text;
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
        let mut expected = terms::AlternativeCost::mana_only(
            terms::KeywordId("702.140a/mutate"),
            cost,
            terms::ZoneName::Hand,
        );
        expected.form = terms::CastFormKind::Mutating;
        expected.target = Some(Box::new(card_text::target(
            1,
            card_text::creature() & !card_text::subtype(HUMAN) & card_text::same_owner_as(THIS),
        )));
        assert_eq!(
            keyword.alternative_cost(),
            Some(expected),
            "702.140a: mutate says mutating and its target on its own cost; no keyword id compare in cast_form"
        );
        assert_eq!(keyword.abilities().len(), 1);
    }
}

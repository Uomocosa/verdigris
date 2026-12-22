use crate::prelude::*;

/// 702.103a
///
/// Bestow represents a static ability that functions in any zone from which you could play
/// the card it’s on. “Bestow [cost]” means “As you cast this spell, you may choose to cast
/// it bestowed. If you do, you pay [cost] rather than its mana cost.” Casting a spell using
/// its bestow ability follows the rules for paying alternative costs (see 601.2b and
/// 601.2f–h).
///
/// 702.103b As a spell cast bestowed is put onto the stack, it becomes an Aura enchantment
/// and gains enchant creature. It is a bestowed Aura spell, and the permanent it becomes as
/// it resolves will be a bestowed Aura. These effects last until the spell or the permanent
/// it becomes ceases to be bestowed (see rules 702.103e–g). Because the spell is an Aura
/// spell, its controller must choose a legal target for that spell as defined by its enchant
/// creature ability and rule 601.2c. See also rule 303.4.
///
/// 702.103d When casting a spell bestowed, only its characteristics as modified by the
/// bestow ability are evaluated to determine if it can be cast.
///
/// # Notes
///
/// The cost is carried as keyword data (`terms::AlternativeCost`, from the caster's hand):
/// its mana part locks in at 601.2f like any mana cost. The bestowed characteristics are
/// the `CastForm::Bestowed` considered definition (702.103b/d), and bestowed is a state on
/// the spell (`terms::Bestowed`) carried to the permanent it becomes.
///
/// Not implemented yet (the next job, ceasing to be bestowed):
///
/// 702.103c If a bestowed Aura spell is copied, the copy is also a bestowed Aura spell. Any
/// rule that refers to a spell cast bestowed applies to the copy as well.
///
/// 702.103e As a bestowed Aura spell begins resolving, if its target is illegal, it ceases
/// to be bestowed and the effect making it an Aura spell ends. It continues resolving as a
/// creature spell. See rule 608.3b.
///
/// 702.103f If a bestowed Aura becomes unattached, it ceases to be bestowed. If a bestowed
/// Aura is attached to an illegal object or player, it becomes unattached and ceases to be
/// bestowed. This is an exception to rule 704.5m.
///
/// 702.103g If a bestowed Aura phases in unattached, it ceases to be bestowed. See rule
/// 702.26, “Phasing.”
///
/// Difference: 702.103a says bestow “functions in any zone from which you could play the
/// card it’s on” (702.103d's example: a creature card cast bestowed from the top of a
/// library), but the alternative cost here is usable from the hand only, the only zone
/// the cast-from-zone machinery can play a card from today. The words it misses are the
/// “any zone from which you could play the card it’s on” above.
#[must_use]
pub fn bestow(mana: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::AlternativeCost::mana_only(ID, mana, terms::ZoneName::Hand),
        |_alternative_cost| Vec::new(),
    )
}

pub const ID: terms::KeywordId = terms::KeywordId("702.103a/bestow");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::bestow;

    #[test]
    fn test_usage() {
        let cost = logic::Cost {
            generic: 4,
            green: 1,
            ..logic::Cost::default()
        };
        let keyword = bestow(cost);
        assert_eq!(keyword.id, terms::KeywordId("702.103a/bestow"));
        assert_eq!(
            keyword.params::<terms::AlternativeCost>().map(|cost| cost.mana),
            Some(cost),
            "702.103a: bestow [cost] is paid rather than the mana cost"
        );
        assert_eq!(keyword.abilities(), Vec::new());
    }
}

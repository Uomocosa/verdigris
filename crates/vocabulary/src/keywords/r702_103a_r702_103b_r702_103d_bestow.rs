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
/// The cost is an ability of the spell (`YOU.may(pay(mana)).rather_than(MANA_COST)`,
/// from the caster's hand): its mana part locks in at 601.2f like any mana cost. The
/// bestowed characteristics are
/// the `CastForm::Bestowed` considered definition (702.103b/d): it reads the types,
/// subtype and enchant ability this keyword writes (`if_(cost(ID).was_paid()).becomes(..)
/// .gains(..)`), and derives only what 702.103b says beyond that line — no longer a
/// creature (its creature subtypes go with the creature type, 205.1a) and no
/// power/toughness, not a creature (208.3). Bestowed is a state on the spell
/// (`terms::Bestowed`) carried to the permanent it becomes.
///
/// Ceasing to be bestowed is removing `Bestowed` (and `Enchanting` where the permanent
/// becomes unattached); characteristics then read the printed card again:
///
/// 702.103c If a bestowed Aura spell is copied, the copy is also a bestowed Aura spell. Any
/// rule that refers to a spell cast bestowed applies to the copy as well.
///
/// `perform_copies` (707.10) puts `Bestowed` on the copy, as on the original. No card in
/// the pool copies a bestowed spell today (the copiers that copy the spell that has them —
/// storm, demonstrate, replicate, casualty, conspire — are on no bestow card, and every
/// copy-target-spell card copies only an instant or sorcery spell), so 702.103c has no
/// `MockGame` test yet; it is proven only by that carry plus the resolution path it feeds.
///
/// 702.103e As a bestowed Aura spell begins resolving, if its target is illegal, it ceases
/// to be bestowed and the effect making it an Aura spell ends. It continues resolving as a
/// creature spell. See rule 608.3b.
///
/// In `r608_3a_permanent_enters`: the spell enters as the printed creature, unattached.
///
/// 702.103f If a bestowed Aura becomes unattached, it ceases to be bestowed. If a bestowed
/// Aura is attached to an illegal object or player, it becomes unattached and ceases to be
/// bestowed. This is an exception to rule 704.5m.
///
/// In `r704_5m_aura_illegal`, at the state-based check: `Bestowed` and `Enchanting` are
/// removed and the permanent stays on the battlefield. A deliberate Detach (701.3d) ends
/// the same way at the next state-based check through that file's unattached-bestowed
/// pass; no card in the pool detaches an Aura, so that path has no `MockGame` test.
///
/// 702.103g If a bestowed Aura phases in unattached, it ceases to be bestowed. See rule
/// 702.26, “Phasing.”
///
/// In `r702_26c_phase_in`, where `Enchanting` is dropped for a direct phase-in (702.26i).
///
/// Difference: 702.103a says bestow “functions in any zone from which you could play the
/// card it’s on” (702.103d's example: a creature card cast bestowed from the top of a
/// library), but the alternative cost here is usable from the hand only, the only zone
/// the cast-from-zone machinery can play a card from today. The words it misses are the
/// “any zone from which you could play the card it’s on” above.
#[keyword(ID)]
pub fn bestow(mana: logic::Cost) -> logic::Keyword {
    YOU.may(pay(mana)).rather_than(MANA_COST).bestowed();
    if_(cost(ID).was_paid()).becomes(ENCHANTMENT & AURA).gains(enchant(creature()))
}

pub const ID: terms::KeywordId = terms::KeywordId("702.103a/bestow");

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::prelude::*;
    use crate::terms;

    use super::bestow;

    #[test]
    fn test_usage() {
        let mana = logic::Cost {
            generic: 4,
            green: 1,
            ..logic::Cost::default()
        };
        let keyword = bestow(mana);
        assert_eq!(keyword.id, terms::KeywordId("702.103a/bestow"));
        assert_eq!(
            keyword.alternative_cost().map(|cost| cost.mana),
            Some(mana),
            "702.103a: bestow [cost] is paid rather than the mana cost"
        );
        assert_eq!(keyword.abilities().len(), 3);
        let mut bestowed_cost = terms::AlternativeCost::mana_only(
            terms::KeywordId("702.103a/bestow"),
            mana,
            terms::ZoneName::Hand,
        );
        bestowed_cost.form = terms::CastFormKind::Bestowed;
        assert_eq!(
            keyword.alternative_cost(),
            Some(bestowed_cost),
            "702.103a: bestow says bestowed on itself, so no keyword id in cast_form"
        );
        assert_eq!(
            keyword.abilities()[1..],
            if_(cost(super::ID).was_paid()).becomes(ENCHANTMENT & AURA).gains(enchant(creature())),
            "702.103b: it becomes an Aura enchantment and gains enchant creature"
        );
    }
}

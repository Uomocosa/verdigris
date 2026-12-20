use std::borrow::Cow;

use crate::logic;
use crate::terms;

/// 601.2b
///
/// If the spell is modal, the player announces the mode choice (see rule 700.2). If the
/// player wishes to splice any cards onto the spell (see rule 702.47), they reveal those cards in
/// their hand. If the spell has alternative or additional costs that will be paid as it’s being
/// cast such as buyback or kicker costs (see rules 118.8 and 118.9), the player announces their
/// intentions to pay any or all of those costs (see rule 601.2f). A player can’t apply two
/// alternative methods of casting or two alternative costs to a single spell. If the spell has a
/// variable cost that will be paid as it’s being cast (such as an {X} in its mana cost; see rule
/// 107.3), the player announces the value of that variable. If the value of that variable is
/// defined in the text of the spell by a choice that player would make later in the announcement
/// or resolution of the spell, that player makes that choice at this time instead of that later
/// time. If a cost that will be paid as the spell is being cast includes hybrid mana symbols, the
/// player announces the nonhybrid equivalent cost they intend to pay. If a cost that will be paid
/// as the spell is being cast includes Phyrexian mana symbols, the player announces whether they
/// intend to pay 2 life or a corresponding colored mana cost for each of those symbols.
/// Previously made choices (such as choosing to cast a spell with flashback from a graveyard or
/// choosing to cast a creature with morph face down) may restrict the player’s options when
/// making these choices.
///
/// # See also
///
/// 118.9a Only one alternative cost can be applied to any one spell as it’s being cast. The
/// controller of the spell announces their intentions to pay that cost as described in rule
/// 601.2b.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CastForm {
    /// 601.2a: the card as printed, for its mana cost.
    #[default]
    Normal,
    /// 118.9: an alternative cost, named by the keyword that grants it (flashback, 702.34a;
    /// warp, 702.185a; ...). The cost data stays in that keyword's parameters
    /// (`terms::AlternativeCost`).
    Alternative(terms::KeywordId),
}

#[rustfmt::skip]
impl CastForm {
    /// 601.3e: the definition whose characteristics are considered to determine if the
    /// card is legal to cast in this form. `Normal` and `Alternative` both give the
    /// printed card today (118.9c: "An alternative cost doesn’t change a spell’s mana
    /// cost, only what its controller has to pay to cast it"); a later form
    /// (face down, 708.4; a back face, 712.11c; a split half, 709.3a; prototype,
    /// 718.3a; bestow, 702.103d) will give its own definition here, and legality,
    /// listing and the cast all read it through this one seam. Adding such a
    /// variant also means filling in the other places that match on the form:
    /// the zone-permission facts in `form_facts`, `Rules::announced_form_usable`,
    /// the Cast-only zone rules in `base_rules`, and the listing's `forms_for`;
    /// those matches are exhaustive, so a new variant does not compile until
    /// each one decides what the form may do.
    #[must_use]
    pub const fn considered_definition<'definition>(
        &self,
        printed: &'definition logic::CardDefinition,
    ) -> Cow<'definition, logic::CardDefinition> {
        Cow::Borrowed(printed)
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::logic;
    use crate::terms;

    use super::CastForm;

    #[test]
    fn test_usage() {
        let form = CastForm::Alternative(terms::KeywordId("702.34a/flashback"));
        assert_eq!(CastForm::default(), CastForm::Normal);
        assert_ne!(form, CastForm::Normal);
        assert_eq!(
            form,
            CastForm::Alternative(terms::KeywordId("702.34a/flashback"))
        );
        let copied = form;
        assert_eq!(copied, form);
        let printed = cards::creature(
            "Test Bear",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        for candidate in [CastForm::Normal, form] {
            assert_eq!(
                candidate.considered_definition(&printed).as_ref(),
                &printed,
                "601.3e: today's forms both consider the printed card"
            );
        }
    }
}

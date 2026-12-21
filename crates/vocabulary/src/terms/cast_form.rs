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
    /// 702.37a: cast face down as a 2/2 creature with no text, no name, no subtypes, and no mana
    /// cost, named by the face-down ability that grants it (morph, 702.37a). The {3} is an
    /// alternative cost (702.37c), and the considered characteristics are the ones that ability
    /// lists (708.4, 601.3e).
    FaceDown(terms::KeywordId),
}

impl CastForm {
    /// 601.3e: the definition whose characteristics are considered to determine if the
    /// card is legal to cast in this form. `Normal` and `Alternative` give the printed card
    /// (118.9c: "An alternative cost doesn’t change a spell’s mana cost, only what its
    /// controller has to pay to cast it"); `FaceDown` gives the definition the face-down
    /// ability lists (708.4: "effects that care about the characteristics of a spell will
    /// see only the face-down spell’s characteristics"). A later form (a back face,
    /// 712.11c; a split half, 709.3a; prototype, 718.3a; bestow, 702.103d) will give its own
    /// definition here, and legality, listing and the cast all read it through this one seam.
    #[must_use]
    pub fn considered_definition<'definition>(
        &self,
        printed: &'definition logic::CardDefinition,
    ) -> Cow<'definition, logic::CardDefinition> {
        match self {
            Self::Normal | Self::Alternative(_) => Cow::Borrowed(printed),
            Self::FaceDown(id) => {
                printed.face_down_ability(*id).map_or(Cow::Borrowed(printed), |ability| {
                    Cow::Owned(ability.face_down_definition())
                })
            }
        }
    }

    /// The form an announced alternative cost on a spell of this printed card is: `FaceDown`
    /// when the cost's keyword is a face-down ability (702.37c: morph's {3} "follows the rules
    /// for paying alternative costs"), `Alternative` otherwise. This is the one decode from the
    /// one announced-form memory (`stack::CastWithAlternativeCost`).
    #[must_use]
    pub fn for_alternative_cost(printed: &logic::CardDefinition, id: terms::KeywordId) -> Self {
        if printed.face_down_ability(id).is_some() {
            Self::FaceDown(id)
        } else {
            Self::Alternative(id)
        }
    }

    /// 702.37a: the face-down ability named by a `FaceDown` form on this printed card.
    #[must_use]
    pub fn face_down_ability(
        &self,
        printed: &logic::CardDefinition,
    ) -> Option<terms::FaceDownAbility> {
        match self {
            Self::FaceDown(id) => printed.face_down_ability(*id),
            Self::Normal | Self::Alternative(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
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
                "601.3e: Normal and Alternative both consider the printed card"
            );
        }
        let morph = CastForm::FaceDown(terms::KeywordId("702.37a/morph"));
        let with_morph = printed.keyword(keywords::morph(cost![2]));
        let face_down = morph.considered_definition(&with_morph);
        assert_eq!(face_down.type_line.types, vec![terms::CardType::Creature]);
        assert!(face_down.name.is_empty(), "702.37a: no name");
        assert_eq!(
            CastForm::for_alternative_cost(&with_morph, terms::KeywordId("702.37a/morph")),
            morph,
            "702.37c: morph's alternative cost is the face-down form"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&with_morph, terms::KeywordId("702.34a/flashback")),
            CastForm::Alternative(terms::KeywordId("702.34a/flashback"))
        );
        assert_eq!(
            morph.face_down_ability(&with_morph).map(|ability| ability.cast_cost),
            Some(cost![3])
        );
    }
}

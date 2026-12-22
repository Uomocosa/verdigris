use std::borrow::Cow;

use crate::AURA;
use crate::CREATURE_TYPES;
use crate::card_text;
use crate::keywords;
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
    /// 702.103a: cast bestowed, named by the keyword that grants it (bestow, 702.103a). The
    /// cost data stays in that keyword's parameters (`terms::AlternativeCost`); the spell
    /// becomes an Aura enchantment with enchant creature as it is put on the stack (702.103b),
    /// and only its characteristics as modified by bestow are evaluated to determine if it
    /// can be cast (702.103d, 601.3e).
    Bestowed(terms::KeywordId),
    /// 702.146a: cast transformed, named by the keyword that grants it (disturb,
    /// 702.146a, or `more_than_meets_the_eye`, 702.162a). The cost data stays in that
    /// keyword's parameters (`terms::AlternativeCost`); the spell is put on the stack
    /// with its back face up (712.11a) and has only the characteristics of its back
    /// face (712.8c), and a resolving permanent spell enters with its back face up
    /// (702.146b, 712.13).
    BackFace(terms::KeywordId),
    /// 702.160a: cast prototyped, named by the keyword that grants it (prototype,
    /// 702.160a). The cost data stays in that keyword's parameters
    /// (`terms::PrototypeAbility`, from hand); the considered definition uses only the
    /// alternative mana cost, power and toughness (718.3a–b), and prototyped is a state
    /// on the spell (`terms::Prototyped`) carried to the permanent it becomes (718.3b).
    Prototype(terms::KeywordId),
}

impl CastForm {
    /// 601.3e: the definition whose characteristics are considered to determine if the
    /// card is legal to cast in this form. `Normal` and `Alternative` give the printed card
    /// (118.9c: "An alternative cost doesn’t change a spell’s mana cost, only what its
    /// controller has to pay to cast it"); `FaceDown` gives the definition the face-down
    /// ability lists (708.4: “effects that care about the characteristics of a spell will
    /// see only the face-down spell’s characteristics”); `Bestowed` gives the printed card
    /// as bestow modifies it (702.103d: “only its characteristics as modified by the bestow
    /// ability are evaluated”): no longer a creature, an Aura enchantment with enchant
    /// creature and no power/toughness (702.103b, 208.3); `Prototype` gives the printed card
    /// with only its alternative set (718.3a: “use only its alternative power, toughness, and
    /// mana cost when evaluating those characteristics to see if it can be cast”). A later
    /// form (a back face, 712.11c; a split half, 709.3a) will give its own definition here,
    /// and legality, listing and the cast all read it through this one seam.
    #[must_use]
    pub fn considered_definition<'definition>(
        &self,
        printed: &'definition logic::CardDefinition,
    ) -> Cow<'definition, logic::CardDefinition> {
        match self {
            Self::Normal | Self::Alternative(_) => Cow::Borrowed(printed),
            Self::BackFace(_) => Cow::Owned(back_face_definition(printed)),
            Self::Bestowed(_) => Cow::Owned(bestowed_definition(printed)),
            Self::Prototype(id) => {
                printed.prototype_ability(*id).map_or(Cow::Borrowed(printed), |ability| {
                    Cow::Owned(ability.prototyped_definition(printed))
                })
            }
            Self::FaceDown(id) => {
                printed.face_down_ability(*id).map_or(Cow::Borrowed(printed), |ability| {
                    Cow::Owned(ability.face_down_definition())
                })
            }
        }
    }

    /// The keyword that grants this form, if any: `None` for `Normal`, the keyword id for
    /// `Alternative`, `FaceDown` and `Bestowed`.
    #[must_use]
    pub const fn keyword_id(&self) -> Option<terms::KeywordId> {
        match self {
            Self::Normal => None,
            Self::Alternative(keyword)
            | Self::FaceDown(keyword)
            | Self::Bestowed(keyword)
            | Self::BackFace(keyword)
            | Self::Prototype(keyword) => Some(*keyword),
        }
    }

    /// The form an announced alternative cost on a spell of this printed card is: `FaceDown`
    /// when the cost's keyword is a face-down ability (702.37c: morph's {3} "follows the rules
    /// for paying alternative costs"), `Bestowed` when the cost's keyword is bestow
    /// (702.103b: the spell cast bestowed becomes an Aura spell), `Alternative` otherwise.
    /// This is the one decode from the one announced-form memory
    /// (`stack::CastWithAlternativeCost`).
    #[must_use]
    pub fn for_alternative_cost(printed: &logic::CardDefinition, id: terms::KeywordId) -> Self {
        if printed.face_down_ability(id).is_some() {
            Self::FaceDown(id)
        } else if id == keywords::bestow::ID {
            Self::Bestowed(id)
        } else if id == keywords::disturb::ID || id == keywords::more_than_meets_the_eye::ID {
            Self::BackFace(id)
        } else if id == keywords::prototype::ID {
            Self::Prototype(id)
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
            Self::Normal
            | Self::Alternative(_)
            | Self::Bestowed(_)
            | Self::BackFace(_)
            | Self::Prototype(_) => None,
        }
    }
}

/// 712.8c: the printed card with its back face up, for a card cast transformed. A
/// single-faced card has no back to turn to, so it stays as printed.
fn back_face_definition(printed: &logic::CardDefinition) -> logic::CardDefinition {
    let mut back = printed.clone();
    back.set_up(terms::Face::Back);
    back
}

/// 702.103b: the printed card as bestow modifies it. It becomes an Aura enchantment and
/// gains enchant creature; it is no longer a creature (its creature subtypes go with the
/// creature type, 205.1a) and, not a creature, it has no power/toughness (208.3). Its mana
/// cost is unchanged (118.9c), so its mana value is the printed one.
fn bestowed_definition(printed: &logic::CardDefinition) -> logic::CardDefinition {
    let mut bestowed = printed.clone();
    bestowed.type_line.types.retain(|card_type| *card_type != terms::CardType::Creature);
    if !bestowed.type_line.types.contains(&terms::CardType::Enchantment) {
        bestowed.type_line.types.push(terms::CardType::Enchantment);
    }
    bestowed.type_line.subtypes.retain(|subtype| !CREATURE_TYPES.contains(subtype));
    if !bestowed.type_line.subtypes.contains(&AURA) {
        bestowed.type_line.subtypes.push(AURA);
    }
    bestowed.power_toughness = None;
    let enchant = keywords::enchant(card_text::creature());
    if !bestowed.keywords().any(|keyword| keyword == enchant) {
        bestowed.text.push(logic::Ability::from(enchant));
    }
    bestowed
}

#[cfg(test)]
mod tests {
    use crate::AURA;
    use crate::WOLF;
    use crate::card_text;
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::CastForm;

    #[test]
    fn test_usage() {
        let form = CastForm::Alternative(terms::KeywordId("702.34a/flashback"));
        assert_eq!(
            form.keyword_id(),
            Some(terms::KeywordId("702.34a/flashback"))
        );
        assert_eq!(CastForm::Normal.keyword_id(), None);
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
        let bestow = CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let with_bestow = cards::creature(
            "Test Wolf",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 3,
                toughness: 1,
            },
        )
        .keyword(keywords::bestow(logic::Cost {
            generic: 4,
            green: 1,
            ..logic::Cost::default()
        }))
        .subtype(WOLF);
        let bestowed = bestow.considered_definition(&with_bestow);
        assert_eq!(
            bestowed.type_line.types,
            vec![terms::CardType::Enchantment],
            "702.103b: a bestowed spell becomes an Aura enchantment, not a creature"
        );
        assert_eq!(
            bestowed.type_line.subtypes,
            vec![AURA],
            "702.103b: Aura replaces the creature subtypes"
        );
        assert_eq!(bestowed.power_toughness, None, "208.3: no creature, no P/T");
        assert_eq!(
            bestowed.enchant(),
            Some(card_text::creature()),
            "702.103b: gains enchant creature"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&with_bestow, terms::KeywordId("702.103a/bestow")),
            bestow,
            "702.103a: bestow's alternative cost is the bestowed form"
        );
    }

    #[test]
    fn back_face_form_considered_definition_is_the_back_face() {
        let disturb = CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
        let front = cards::creature(
            "Test Bear",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        let mut phantom = front.front().clone();
        phantom.name = "Test Phantom".into();
        let two_faced = logic::CardDefinition::DoubleFaced {
            kind: logic::DoubleFacedKind::Nonmodal,
            front: Box::new(front.front().clone()),
            back: Box::new(phantom),
            up: terms::Face::Front,
        };
        let back_face = disturb.considered_definition(&two_faced);
        assert_eq!(
            (back_face.name.as_str(), back_face.up()),
            ("Test Phantom", terms::Face::Back),
            "712.8c: cast transformed, only the back face, back face up"
        );
        assert_eq!(
            CastForm::for_alternative_cost(&two_faced, terms::KeywordId("702.146a/disturb")),
            disturb,
            "702.146a: disturb's alternative cost is the back-face form"
        );
        assert_eq!(
            CastForm::for_alternative_cost(
                &two_faced,
                terms::KeywordId("702.162a/more-than-meets-the-eye")
            ),
            CastForm::BackFace(terms::KeywordId("702.162a/more-than-meets-the-eye")),
            "702.162a: the converted cost is the back-face form"
        );
    }

    #[test]
    fn prototype_form_considered_definition_is_the_alternative_set() {
        let prototype = CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
        let printed = cards::artifact_creature("Test Goliath", cost![10], pt!(10, 10))
            .keyword(keywords::prototype(cost![3, G, G], pt!(3, 5)));
        let prototyped = prototype.considered_definition(&printed);
        assert_eq!(prototyped.cost, cost![3, G, G]);
        assert_eq!(prototyped.power_toughness, Some(pt!(3, 5)));
        assert_eq!(prototyped.colors(), vec![terms::Color::Green]);
        assert_eq!(
            CastForm::for_alternative_cost(&printed, terms::KeywordId("702.160a/prototype")),
            prototype,
            "702.160a: prototype's alternative cost is the prototyped form"
        );
        assert_eq!(
            prototype.keyword_id(),
            Some(terms::KeywordId("702.160a/prototype"))
        );
    }
}

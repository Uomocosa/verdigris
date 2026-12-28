use crate::prelude::*;

/// 702.37a
///
/// Morph is a static ability that functions in any zone from which you could play the card it’s
/// on, and the morph effect works any time the card is face down. “Morph [cost]” means “You may
/// cast this card as a 2/2 face-down creature with no text, no name, no subtypes, and no mana
/// cost by paying {3} rather than paying its mana cost.” (See rule 708, “Face-Down Spells and
/// Permanents.”)
///
/// # See also
///
/// 702.37c To cast a card using its morph ability, turn it face down and announce that you’re
/// using a morph ability. It becomes a 2/2 face-down creature card with no text, no name, no
/// subtypes, and no mana cost. Any effects or prohibitions that would apply to casting a card
/// with these characteristics (and not the face-up card’s characteristics) are applied to casting
/// this card. These values are the copiable values of that object’s characteristics. (See rule
/// 613, “Interaction of Continuous Effects,” and rule 707, “Copying Objects.”) Put it onto the
/// stack (as a face-down spell with the same characteristics), and pay {3} rather than pay its
/// mana cost. This follows the rules for paying alternative costs. You can use a morph ability to
/// cast a card from any zone from which you could normally cast it. When the spell resolves, it
/// enters the battlefield with the same characteristics the spell had. The morph effect applies to
/// the face-down object wherever it is, and it ends when the permanent is turned face up.
///
/// # Notes
///
/// Turning a face-down permanent face up by paying the morph cost (702.37e, a special action
/// under 116.2b) is `r116_2b_turn_face_up` (pay) and `r708_8_turn_face_up` (perform, then check
/// turned-face-up triggers on the face-up permanent). The keyword body says both halves:
/// `THIS.may_be_cast_as(FACE_DOWN_2_2).by(pay({3}).rather_than(MANA_COST))` (702.37a, 702.37c)
/// and `THIS.may_be_turned_face_up().by(pay(cost))` (702.37e), each the turn-up and cast halves
/// of one alternative-cost carrier (`listed` / `turn_up_cost` on `terms::ActionCost`), which
/// `CardDefinition::face_down_abilities` merges back into the one `terms::FaceDownAbility` —
/// never by comparing keyword ids. `may_be_cast_as` gives no zone permission: like
/// `may_be_cast()`, only “any zone from which you could play the card” (702.37c), and the
/// face-down form is reached only through the announced `CastForm::FaceDown(702.37a/morph)`
/// (601.2b). The {3} cast cost is an alternative cost (702.37c: “This follows the rules for
/// paying alternative costs”), so no other alternative cost can be paid with it (118.9a).
#[keyword(ID)]
pub fn morph(cost: logic::Mana) -> logic::Keyword {
    morph_abilities(cost)
}

/// Morph's two halves (702.37a, 702.37e), shared with megamorph (702.37b): cast face
/// down for {3}, turn face up for [cost]. The enclosing keyword stamps its own id.
pub(crate) fn morph_abilities(cost: logic::Mana) -> Vec<terms::Modification> {
    vec![
        THIS.may_be_cast_as(FACE_DOWN_2_2).by(pay(cost![3]).rather_than(MANA_COST)),
        THIS.may_be_turned_face_up().by(pay(cost)),
    ]
}

pub const ID: terms::KeywordId = terms::KeywordId("702.37a/morph");

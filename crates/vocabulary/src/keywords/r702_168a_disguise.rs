use crate::prelude::*;

/// 702.168a
///
/// Disguise is a static ability that functions in any zone from which you could play the card
/// it’s on, and the disguise effect works any time the card is face down. “Disguise [cost]”
/// means “You may cast this card as a 2/2 face-down creature with ward {2}, no name, no
/// subtypes, and no mana cost by paying {3} rather than paying its mana cost.” (See rule 708,
/// “Face-Down Spells and Permanents.”)
///
/// # See also
///
/// 702.168b To cast a card using its disguise ability, turn the card face down and announce
/// that you are using a disguise ability. It becomes a 2/2 face-down creature card with ward
/// {2}, no name, no subtypes, and no mana cost. Any effects or prohibitions that would apply
/// to casting a card with these characteristics (and not the face-up card’s characteristics)
/// are applied to casting this card. These values are the copiable values of that object’s
/// characteristics. (See rule 613, “Interaction of Continuous Effects,” and rule 707,
/// “Copying Objects.”) Put it onto the stack (as a face-down spell with the same
/// characteristics), and pay {3} rather than pay its mana cost. This follows the rules for
/// paying alternative costs. You can use a disguise ability to cast a card from any zone from
/// which you could normally cast it. When the spell resolves, it enters the battlefield with
/// the same characteristics the spell had. The disguise effect applies to the face-down object
/// wherever it is, and it ends when the permanent is turned face up.
///
/// # Notes
///
/// Morph and disguise are two keywords with one mechanism (702.37a, 702.168a): casting face
/// down (601.2a, 708.4), entering face down and turning face up (702.168d, a special action
/// under 116.2b, performed by `r708_8_turn_face_up`) are the shared `FaceDownAbility`
/// parameters here — only the listed characteristics and the turn-up cost differ. Ward {2} is
/// one of the listed characteristics (708.2: “no characteristics other than those listed by
/// the ability or rules that allowed the spell or permanent to be face down”), so it is a
/// copiable value of the face-down spell and permanent and is gone when the permanent is
/// turned face up; a disguise card an effect turned face down has only what that effect lists
/// and can still be turned face up for its disguise cost, because the cost is read from the
/// printed card (702.168d: “show all players what the permanent’s disguise cost would be if it
/// were face up, pay that cost, then turn the permanent face up”). The {3} cast cost is an
/// alternative cost (702.168b: “This follows the rules for paying alternative costs”), so no
/// other alternative cost can be paid with it (118.9a). The keyword carries no normal
/// `abilities()`: a face-up card has no disguise ability in play; the face-down form is
/// reached only through the announced `CastForm::FaceDown(702.168a/disguise)` (601.2b).
///
/// 702.168e If a permanent’s disguise cost includes X, other abilities of that permanent may
/// also refer to X. The value of X in those abilities is equal to the value of X chosen as the
/// disguise special action was taken.
///
/// An X in the disguise cost is not modelled yet (J08.9, as 702.37f for morph): the turn-up
/// legality refuses a variable turn-up cost until the X choice exists.
#[must_use]
pub fn disguise(cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::FaceDownAbility {
            id: ID,
            cast_cost: cost![3],
            turn_up_cost: cost,
            turn_up_cause: terms::EventId("702.168d/turn-face-up"),
            listed: terms::FaceDownCharacteristics::default().keyword(ward(cost![2])),
            turned_up: Vec::new(),
        },
        |_| Vec::new(),
    )
}

pub const ID: terms::KeywordId = terms::KeywordId("702.168a/disguise");

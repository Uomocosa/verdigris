use crate::prelude::*;

/// 702.37b
///
/// Megamorph is a variant of the morph ability. “Megamorph [cost]” means “You may cast this
/// card as a 2/2 face-down creature with no text, no name, no subtypes, and no mana cost by
/// paying {3} rather than paying its mana cost” and “As this permanent is turned face up, put
/// a +1/+1 counter on it if its megamorph cost was paid to turn it face up.” A megamorph cost
/// is a morph cost.
///
/// # See also
///
/// 702.37e Any time you have priority, you may turn a face-down permanent you control with a
/// morph ability face up. This is a special action; it doesn’t use the stack (see rule 116). To
/// do this, show all players what the permanent’s morph cost would be if it were face up, pay
/// that cost, then turn the permanent face up. (If the permanent wouldn’t have a morph cost if
/// it were face up, it can’t be turned face up this way.) The morph effect on it ends, and it
/// regains its normal characteristics. Any abilities relating to the permanent entering the
/// battlefield don’t trigger when it’s turned face up and don’t have any effect, because the
/// permanent has already entered the battlefield.
///
/// # Notes
///
/// Morph, megamorph and disguise are one mechanism (702.37a, 702.37b, 702.168a): casting face
/// down, entering face down and turning face up by paying the cost are the shared
/// `FaceDownAbility` (702.37e, a special action under 116.2b, performed by
/// `r708_8_turn_face_up`); only the turn-up cause and this counter differ. “A megamorph cost is
/// a morph cost” (702.37b), so anything that works for a morph card works for a megamorph card,
/// but megamorph keeps its own keyword id (`702.37b/megamorph`): `has(morph())` is false for a
/// megamorph permanent today, recorded here until a card asks for morph by that name. The
/// counter is a `TurnedUpModification` on the `FaceDownAbility`, applied by `r708_8` while the
/// permanent is being turned face up (708.11; 614.1e makes “As [this permanent] is turned
/// face up” a replacement effect), and only when the `TurnFaceUp` cause is this ability's own
/// (`702.37b/turn-face-up`): turned face up some other way (a manifest turned face up by paying
/// its mana cost, Scryfall ruling on Ainok Survivalist, 2015-02-25) puts no counter. The
/// keyword carries no normal `abilities()`: a face-up card has no megamorph ability in play;
/// the face-down form is reached only through the announced
/// `CastForm::FaceDown(702.37b/megamorph)` (601.2b). The megamorph cost is this keyword's
/// parameter, read back by `CardDefinition::face_down_abilities` as the `FaceDownAbility`
/// carrying the counter above. Its {3} cast cost is an alternative
/// cost (702.37c, carried by the shared morph text).
///
/// 702.37f If a permanent’s morph cost includes X, other abilities of that permanent may also
/// refer to X. The value of X in those abilities is equal to the value of X chosen as the
/// morph special action was taken.
///
/// An X in the megamorph cost is not modelled yet (J08.9): the turn-up legality refuses a
/// variable turn-up cost until the X choice exists, as for morph and disguise.
#[keyword(ID)]
pub fn megamorph(cost: logic::Cost) -> logic::Keyword {}

pub const ID: terms::KeywordId = terms::KeywordId("702.37b/megamorph");

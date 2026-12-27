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
/// counter sentence is printed like Bubble Smuggler's: `statics::as_turned_face_up` (a
/// replacement on `TurnFaceUp`, 708.11; 614.1e makes “As [this permanent] is turned face up”
/// a replacement effect), applied by `r708_8` while the permanent is being turned face up
/// and gated on `cost(ID).was_paid()` — the turn-up cost being the one paid is read off the
/// `TurnFaceUp` cause (`FaceDownAbility::turn_up_cause`, this keyword's own id): turned
/// face up some other way (a manifest turned face up by paying its mana cost, Scryfall
/// ruling on Ainok Survivalist, 2015-02-25) puts no counter. The
/// keyword body says morph's two halves (cast as `FACE_DOWN_2_2` for {3}, turn up for its
/// cost) plus that counter sentence; a face-up card has no megamorph ability in play, and
/// the face-down form is reached only through the announced
/// `CastForm::FaceDown(702.37b/megamorph)` (601.2b). Its {3} cast cost is an alternative
/// cost (702.37c, carried by the shared morph text).
///
/// 702.37f If a permanent’s morph cost includes X, other abilities of that permanent may also
/// refer to X. The value of X in those abilities is equal to the value of X chosen as the
/// morph special action was taken.
///
/// An X in the megamorph cost is not modelled yet (J08.9): the turn-up legality refuses a
/// variable turn-up cost until the X choice exists, as for morph and disguise.
#[keyword(ID)]
pub fn megamorph(cost: logic::Mana) -> logic::Keyword {
    THIS.may_be_cast_as(FACE_DOWN_2_2).by(pay(cost![3]).rather_than(MANA_COST));
    THIS.may_be_turned_face_up().by(pay(cost));
    statics::as_turned_face_up(1 * PLUS_ONE_PLUS_ONE).if_(card_text::cost(ID).was_paid())
}

pub const ID: terms::KeywordId = terms::KeywordId("702.37b/megamorph");

/// "if its megamorph cost was paid to turn it face up" (702.37b).
#[must_use]
pub fn was_megamorphed() -> logic::Condition {
    cost(ID).was_paid()
}

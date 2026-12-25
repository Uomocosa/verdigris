use crate::prelude::*;

/// 702.75a
///
/// Hideaway is a triggered ability. “Hideaway N” means “When this permanent enters, look at the
/// top N cards of your library. Exile one of them face down and put the rest on the bottom of
/// your library in a random order. The exiled card gains ‘The player who controls the permanent
/// that exiled this card may look at this card in the exile zone.’”
///
/// # See also
///
/// 702.75b Previously, the rules for the hideaway ability caused the permanent to enter the
/// battlefield tapped, and the number of cards the player looked at was fixed at four. Cards
/// printed before this rules change had the printed text “Hideaway” with no numeral after the
/// word. Those older cards have received errata in the Oracle card reference to have
/// “Hideaway 4” and the additional ability “[This permanent] enters tapped.”
///
/// # Notes
///
/// The triggered ability is the whole of 702.75a. Looking at the top N is the general look
/// (`look_at_top`, 701.20e, performed by `r701_20e_look_at_top`): the player picks one of them,
/// and the follow-up gets the picked card (`looked.one()`) and the rest (`looked.rest()`).
/// The picked card is exiled face down (406.3, the [`FACE_DOWN`] designation, set as the exile's
/// own follow-up) and linked to the permanent (`EXILED`, 607.2a), so a linked ability (“cards
/// exiled with this object”, 406.6) finds it. The rest go to the bottom of the library in a random
/// order: `put(..).on_bottom_of(LIBRARY).in_random_order()` shuffles them through the seeded
/// `GameRng` when the put is performed (701.24a, 401.4), not when the look resolves.
///
/// The granted “may look at this card” is that link together with 406.3: the player who controls
/// the permanent that exiled the card — and, per 406.3, any player who once allowed to look may
/// continue to look until it leaves exile (Scryfall ruling 2022-04-29: “Any player who has
/// controlled a permanent with a hideaway ability since a card was exiled with it may look at that
/// card”) — is recorded by the link, not enforced: the headless engine has no per-player
/// visibility, and a face-down exiled card’s lack of characteristics (406.3a) and the pile-keeping
/// of 406.4 are not modelled. 702.75b’s errata (“Hideaway 4”, “[This permanent] enters tapped”) is
/// printed text on those cards, modelled on the card itself, not here.
#[must_use]
pub fn hideaway(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |n| abilities(*n))
}

const ID: terms::KeywordId = terms::KeywordId("702.75a/hideaway");

fn abilities(n: terms::KeywordAmount) -> Vec<terms::Modification> {
    let amount = u32::try_from(*n).unwrap_or(0);
    modifications![whenever(THIS.provided(ENTER), move |_| {
        look_at_top(amount, LIBRARY).then(|looked| {
            exile(looked.one())
                .then(|_| {
                    let exiled = terms::ArgRef::NewObjectIn {
                        object: events::MoveToZone::OBJECT,
                        zone: events::MoveToZone::TO,
                    };
                    linked(exiled, THIS, EXILED)
                })
                .face_down()
                & put(looked.rest()).on_bottom_of(LIBRARY).in_random_order()
        })
    })]
}

use crate::THIS;
use crate::card_text;
use crate::logic;
use crate::terms;

/// 702.15b
///
/// Damage dealt by a source with lifelink causes that source’s controller, or its owner if it has
/// no controller, to gain that much life (in addition to any other results that damage causes). See
/// rule 120.3.
///
/// # Restates
///
/// 120.3f
///
/// Damage dealt by a source with lifelink causes that source’s controller to gain that much life,
/// in addition to the damage’s other results.
#[must_use]
pub fn r702_15b_lifelink() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.15/lifelink");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.whenever(card_text::deals_damage())
            .also(card_text::its_controller().gains_life(card_text::damage_amount())),
    ]
}

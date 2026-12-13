use crate::prelude::*;

/// 702.114a Devoid is a characteristic-defining ability. “Devoid” means “This object is
/// colorless.” This ability functions everywhere, even outside the game. See rule 604.3.
///
/// # Notes
///
/// 604.3 and 613.3: the colour is applied by `Characteristics::from_printed`, before every other
/// layer 5 effect. Only a devoid printed on the card is applied; one granted by an effect is added
/// in layer 6 and does not change the object's colour.
#[must_use]
pub fn devoid() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.114/devoid");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.has_colors([])]
}

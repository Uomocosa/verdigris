use crate::prelude::*;

/// 702.73a Changeling is a characteristic-defining ability. “Changeling” means “This object is
/// every creature type.” This ability works everywhere, even outside the game. See rule 604.3.
///
/// # Notes
///
/// 604.3. Some static abilities are characteristic-defining abilities. A characteristic-defining
/// ability conveys information about an object’s characteristics that would normally be found
/// elsewhere on that object (such as in its mana cost, type line, or power/toughness box).
/// Characteristic-defining abilities can add to or override information found elsewhere on that
/// object. Characteristic-defining abilities function in all zones. They also function outside the
/// game and before the game begins.
///
/// 613.3 applies this by `Characteristics::from_printed`, before every other layer 4 effect. Only a
/// changeling printed on the card is applied; one granted by an effect is added in layer 6 and does
/// not change the object's subtypes (604.3a criterion 2). `CREATURE_TYPES` is the Datalog universe:
/// only the creature-type constants that exist today, not the full 205.3m list; a filter can only
/// name a constant.
#[must_use]
pub fn changeling() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.73/changeling");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.is_every(CREATURE_TYPE)]
}

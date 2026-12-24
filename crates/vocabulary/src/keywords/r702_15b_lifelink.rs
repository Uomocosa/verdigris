use crate::prelude::*;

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
pub fn lifelink() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.15/lifelink");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.provided(DEAL_DAMAGE)
            .also(|damage| damage.source().controller().gain_life(damage.amount()))
    ]
}

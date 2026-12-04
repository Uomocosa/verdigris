use crate::prelude::*;

/// 702.86a Annihilator is a triggered ability. “Annihilator N” means “Whenever this creature
/// attacks, defending player sacrifices N permanents.”
///
/// # Restates
///
/// 702.86b If a creature has multiple instances of annihilator, each triggers separately.
#[must_use]
pub fn annihilator(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.86/annihilator");

fn abilities(keyword: &logic::Keyword) -> Vec<terms::Modification> {
    keyword.params::<terms::KeywordAmount>().map_or_else(Vec::new, |n| {
        vec![
            whenever(
                THIS.provided(ATTACKS),
                DEFENDING_PLAYER.sacrifice(u32::try_from(**n).unwrap_or_default(), permanent()),
            )
            .into(),
        ]
    })
}

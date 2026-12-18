use crate::prelude::*;

/// 702.144a
///
/// Demonstrate is a triggered ability. “Demonstrate” means “When you cast this
/// spell, you may copy it and you may choose new targets for the copy. If you copy the spell,
/// choose an opponent. That player copies the spell and may choose new targets for that
/// copy.”
#[must_use]
pub fn demonstrate() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.144a/demonstrate");

fn abilities() -> Vec<terms::Modification> {
    modifications![whenever(THIS.provided(CAST), |_| YOU
        .may(copy_spell(terms::SpellCopyCount::Once) & copy_spell_for_chosen_opponent())
        .otherwise(logic::Effect::from_kind(terms::EffectKind::Nothing)))]
}

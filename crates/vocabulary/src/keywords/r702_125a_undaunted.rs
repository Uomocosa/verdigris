use crate::cost;
use crate::prelude::*;

/// 702.125a
///
/// Undaunted is a static ability that functions while the spell with undaunted is on the stack.
/// Undaunted means “This spell costs {1} less to cast for each opponent you have.”
///
/// # Restates
///
/// 702.125b Players who have left the game are not counted when determining how many opponents
/// you have.
///
/// 702.125c If a spell has multiple instances of undaunted, each of them applies.
#[must_use]
pub fn undaunted() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.125a/undaunted");

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<crate::events::Cast>(),
        change: terms::Change::CostReduction {
            amount: terms::CostAmount {
                mana: cost![1],
                per: Some(terms::Count::Matching(player() & controlled_by(OPPONENT))),
            },
        },
    })]
}

use crate::cost;
use crate::prelude::*;

/// 702.41a Affinity is a static ability that functions while the spell with affinity is on the
/// stack. “Affinity for [text]” means “This spell costs {1} less to cast for each [text] you
/// control.”
#[must_use]
pub fn affinity_for(text: logic::Filter) -> logic::Keyword {
    logic::Keyword::from_params(ID, text, abilities)
}

const ID: terms::KeywordId = terms::KeywordId("702.41a/affinity");

fn abilities(text: &logic::Filter) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<crate::events::Cast>(),
        change: terms::Change::CostReduction {
            amount: terms::CostAmount {
                mana: cost![1],
                per: Some(terms::Count::Matching(
                    permanent() & text.clone() & controlled_by(YOU),
                )),
            },
        },
    })]
}

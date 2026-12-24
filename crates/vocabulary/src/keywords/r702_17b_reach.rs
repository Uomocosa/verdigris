use crate::keywords;
use crate::prelude::*;

/// 702.17b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. (See rule
/// 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// # Reminder text
///
/// "This creature can block creatures with flying."
#[must_use]
pub fn reach() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.17/reach");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.ignores(keywords::flying::BLOCKERS).when(&block())]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::reach;

    #[test]
    fn reach_ability_matches_its_definition() {
        assert_eq!(reach().id, terms::KeywordId("702.17/reach"));
        assert_eq!(
            reach().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(crate::keywords::flying::BLOCKERS),
                change: terms::Change::AsThough {
                    holder: events::DeclareBlocker::BLOCKER.into(),
                },
            })]
        );
    }
}

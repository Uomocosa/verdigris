use crate::events;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.17b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. (See rule
/// 509, “Declare Blockers Step,” and rule 702.9, “Flying.”)
///
/// # Reminder text
///
/// "This creature can block creatures with flying."
#[must_use]
pub fn r702_17b_reach() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.17/reach");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(keywords::flying::BLOCKERS),
        change: terms::Change::AsThough {
            holder: events::DeclareBlocker::BLOCKER.into(),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::events;
    use crate::keywords;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_17b_reach().id, super::ID);
        assert_eq!(
            super::r702_17b_reach().abilities(),
            super::abilities(&super::r702_17b_reach())
        );
        assert_eq!(
            super::abilities(&super::r702_17b_reach()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(keywords::flying::BLOCKERS),
                change: terms::Change::AsThough {
                    holder: events::DeclareBlocker::BLOCKER.into(),
                },
            })]
        );
    }
}

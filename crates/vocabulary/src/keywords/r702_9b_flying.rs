use crate::card_text;
use crate::events;
use crate::keywords;
use crate::logic;
use crate::terms;

/// 702.9b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. A creature
/// with flying can block a creature with or without flying. (See rule 509, “Declare Blockers Step,”
/// and rule 702.17, “Reach.”)
#[must_use]
pub fn r702_9b_flying() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.9/flying");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.9b/blockers");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::DeclareBlocker>(),
        change: terms::Change::Restrict {
            holder: events::DeclareBlocker::ATTACKER.into(),
            restriction: BLOCKERS.restriction(
                (card_text::has_keyword(keywords::flying::ID)
                    | card_text::has_keyword(keywords::reach::ID))
                .of(events::DeclareBlocker::BLOCKER),
            ),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::events;
    use crate::keywords;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_9b_flying().id, super::ID);
        assert_eq!(
            super::r702_9b_flying().abilities(),
            super::abilities(&super::r702_9b_flying())
        );
        assert_eq!(
            super::abilities(&super::r702_9b_flying()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: super::BLOCKERS.restriction(
                        (card_text::has_keyword(keywords::flying::ID)
                            | card_text::has_keyword(keywords::reach::ID))
                        .of(events::DeclareBlocker::BLOCKER),
                    ),
                },
            })]
        );
    }
}

use crate::events;
use crate::logic;
use crate::logic::event::Event;
use crate::terms;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[must_use]
pub fn r702_20a_vigilance() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.20/vigilance");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::Tap>(),
        change: terms::Change::Skip {
            when: logic::Condition::CausedBy(events::Attack::ID),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_20a_vigilance().id, super::ID);
        assert_eq!(
            super::r702_20a_vigilance().abilities(),
            super::abilities(&super::r702_20a_vigilance())
        );
        assert_eq!(
            super::abilities(&super::r702_20a_vigilance()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            })]
        );
    }
}

use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::rules::traits::event::Event;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[must_use]
pub fn r702_20a_vigilance() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.20/vigilance");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::event::<events::Tap>(),
        change: rules::Change::Skip {
            when: rules::Condition::CausedBy(events::Attack::ID),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::event::Event;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_20a_vigilance().id, super::ID);
        assert_eq!(
            super::r702_20a_vigilance().abilities(),
            super::abilities(&super::r702_20a_vigilance())
        );
        assert_eq!(
            super::abilities(&super::r702_20a_vigilance()),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Tap>(),
                change: rules::Change::Skip {
                    when: rules::Condition::CausedBy(events::Attack::ID),
                },
            })]
        );
    }
}

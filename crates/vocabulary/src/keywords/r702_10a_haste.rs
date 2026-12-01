use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.10a
///
/// Haste is a static ability.
#[must_use]
pub fn r702_10a_haste() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.10/haste");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::Restriction(events::attack::SUMMONING_SICK),
        change: rules::Change::AsThough {
            holder: events::Attack::ATTACKER.into(),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::events;
    use crate::rules;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_10a_haste().id, super::ID);
        assert_eq!(
            super::r702_10a_haste().abilities(),
            super::abilities(&super::r702_10a_haste())
        );
        assert_eq!(
            super::abilities(&super::r702_10a_haste()),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::Restriction(events::attack::SUMMONING_SICK),
                change: rules::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })]
        );
    }
}

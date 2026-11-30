use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn r702_18a_r702_18b_shroud() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: rules::RestrictionId = rules::RestrictionId::rule("702.18a/shroud");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::event::<events::BecomeTarget>(),
        change: rules::Change::Restrict {
            holder: events::BecomeTarget::TARGET.into(),
            restriction: CANT_BE_TARGETED.restriction(!rules::Condition::True),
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
        assert_eq!(super::r702_18a_r702_18b_shroud().id, super::ID);
        assert_eq!(
            super::r702_18a_r702_18b_shroud().abilities(),
            super::abilities(&super::r702_18a_r702_18b_shroud())
        );
        assert_eq!(
            super::abilities(&super::r702_18a_r702_18b_shroud()),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::BecomeTarget>(),
                change: rules::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: super::CANT_BE_TARGETED.restriction(!rules::Condition::True),
                },
            })]
        );
    }
}

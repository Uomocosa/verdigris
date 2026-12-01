use crate::events;
use crate::logic;
use crate::terms;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn r702_18a_r702_18b_shroud() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.18a/shroud");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::BecomeTarget>(),
        change: terms::Change::Restrict {
            holder: events::BecomeTarget::TARGET.into(),
            restriction: CANT_BE_TARGETED.restriction(!logic::Condition::True),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::events;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_18a_r702_18b_shroud().id, super::ID);
        assert_eq!(
            super::r702_18a_r702_18b_shroud().abilities(),
            super::abilities(&super::r702_18a_r702_18b_shroud())
        );
        assert_eq!(
            super::abilities(&super::r702_18a_r702_18b_shroud()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::BecomeTarget>(),
                change: terms::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: super::CANT_BE_TARGETED.restriction(!logic::Condition::True),
                },
            })]
        );
    }
}

use crate::effects;
use crate::events;
use crate::rules;
use crate::terms;

/// 702.3a
///
/// Defender is a static ability.
#[must_use]
pub fn r702_3a_defender() -> terms::Keyword {
    terms::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.3/defender");
pub const CANT_ATTACK: rules::RestrictionId = rules::RestrictionId::rule("702.3b/defender");

fn abilities(_: &terms::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::event::<events::Attack>(),
        change: rules::Change::Restrict {
            holder: events::Attack::ATTACKER.into(),
            restriction: CANT_ATTACK.restriction(!rules::Condition::True),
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
        assert_eq!(super::r702_3a_defender().id, super::ID);
        assert_eq!(
            super::r702_3a_defender().abilities(),
            super::abilities(&super::r702_3a_defender())
        );
        assert_eq!(
            super::abilities(&super::r702_3a_defender()),
            vec![effects::Modification::Rule(rules::RuleChange {
                target: rules::Target::event::<events::Attack>(),
                change: rules::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: super::CANT_ATTACK.restriction(!rules::Condition::True,),
                },
            })]
        );
    }
}

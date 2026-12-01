use crate::events;
use crate::logic;
use crate::terms;

/// 702.10a
///
/// Haste is a static ability.
#[must_use]
pub fn r702_10a_haste() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.10/haste");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
        change: terms::Change::AsThough {
            holder: events::Attack::ATTACKER.into(),
        },
    })]
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use crate::events;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_10a_haste().id, super::ID);
        assert_eq!(
            super::r702_10a_haste().abilities(),
            super::abilities(&super::r702_10a_haste())
        );
        assert_eq!(
            super::abilities(&super::r702_10a_haste()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::attack::SUMMONING_SICK),
                change: terms::Change::AsThough {
                    holder: events::Attack::ATTACKER.into(),
                },
            })]
        );
    }
}

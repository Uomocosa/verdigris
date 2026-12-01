use crate::DAMAGE_MARKED;
use crate::MINUS_ONE_MINUS_ONE;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.80a
///
/// Wither is a static ability. Damage dealt to a creature by a source with wither isn’t marked on
/// that creature. Rather, it causes that source’s controller to put that many -1/-1 counters on
/// that creature. See rule 120.3.
///
/// 702.80b
///
/// If an object changes zones before an effect causes it to deal damage, its last known information
/// is used to determine whether it had wither.
///
/// # Restates
///
/// 120.3d
///
/// Damage dealt to a creature by a source with wither and/or infect causes that source’s controller
/// to put that many -1/-1 counters on that creature.
#[must_use]
pub fn r702_80a_r702_80b_wither() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.80/wither");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::Result(DAMAGE_MARKED),
        change: rules::Change::Instead {
            holder: events::DealDamage::SOURCE.into(),
            when: rules::Condition::True,
            then: rules::Then::Events(vec![rules::EventTemplate::PutCounters {
                who: events::DealDamage::RECIPIENT.into(),
                kind: MINUS_ONE_MINUS_ONE,
                amount: rules::Amount::FromArg(events::DealDamage::AMOUNT),
            }]),
        },
    })]
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        assert_eq!(super::r702_80a_r702_80b_wither().id, super::ID);
        assert_eq!(
            super::r702_80a_r702_80b_wither().abilities(),
            super::abilities(&super::r702_80a_r702_80b_wither())
        );
    }
}

use crate::DAMAGE_MARKED;
use crate::LOSES_LIFE;
use crate::MINUS_ONE_MINUS_ONE;
use crate::counters;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.90b
///
/// Damage dealt to a player by a source with infect doesn’t cause that player to lose life. Rather,
/// it causes that source’s controller to give the player that many poison counters. See rule 120.3.
///
/// # Restates
///
/// 120.3b
///
/// Damage dealt to a player by a source with infect causes that source’s controller to give the
/// player that many poison counters.
///
/// 120.3d
///
/// Damage dealt to a creature by a source with wither and/or infect causes that source’s controller
/// to put that many -1/-1 counters on that creature.
#[must_use]
pub fn r702_90b_infect() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.90/infect");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![
        effects::Modification::Rule(rules::RuleChange {
            target: rules::Target::Result(LOSES_LIFE),
            change: rules::Change::Instead {
                holder: events::DealDamage::SOURCE.into(),
                when: rules::Condition::True,
                then: rules::Then::Events(vec![rules::EventTemplate::PutCounters {
                    who: events::DealDamage::RECIPIENT.into(),
                    kind: counters::POISON,
                    amount: rules::Amount::FromArg(events::DealDamage::AMOUNT),
                }]),
            },
        }),
        effects::Modification::Rule(rules::RuleChange {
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
        }),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        assert_eq!(super::r702_90b_infect().id, super::ID);
        assert_eq!(
            super::r702_90b_infect().abilities(),
            super::abilities(&super::r702_90b_infect())
        );
    }
}

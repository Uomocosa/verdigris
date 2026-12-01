use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.15b
///
/// Damage dealt by a source with lifelink causes that source’s controller, or its owner if it has
/// no controller, to gain that much life (in addition to any other results that damage causes). See
/// rule 120.3.
///
/// # Restates
///
/// 120.3f
///
/// Damage dealt by a source with lifelink causes that source’s controller to gain that much life,
/// in addition to the damage’s other results.
#[must_use]
pub fn r702_15b_lifelink() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.15/lifelink");

fn abilities(_: &keywords::Keyword) -> Vec<effects::Modification> {
    vec![effects::Modification::Rule(rules::RuleChange {
        target: rules::Target::event::<events::DealDamage>(),
        change: rules::Change::Hook {
            holder: events::DealDamage::SOURCE.into(),
            when: rules::Condition::True,
            then: rules::Then::Events(vec![rules::EventTemplate::GainLife {
                who: events::DealDamage::SOURCE.controller(),
                amount: rules::Amount::FromArg(events::DealDamage::AMOUNT),
            }]),
        },
    })]
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        assert_eq!(super::r702_15b_lifelink().id, super::ID);
        assert_eq!(
            super::r702_15b_lifelink().abilities(),
            super::abilities(&super::r702_15b_lifelink())
        );
    }
}

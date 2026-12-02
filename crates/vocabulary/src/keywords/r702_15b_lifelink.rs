use crate::events;
use crate::logic;
use crate::terms;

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
pub fn r702_15b_lifelink() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.15/lifelink");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::event::<events::DealDamage>(),
        change: terms::Change::Hook {
            holder: events::DealDamage::SOURCE.into(),
            when: logic::Condition::True,
            then: terms::Then::Events(vec![terms::EventTemplate::GainLife {
                who: events::DealDamage::SOURCE.controller(),
                amount: terms::Amount::FromArg(events::DealDamage::AMOUNT),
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

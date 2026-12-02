use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.2c
///
/// Any nonzero amount of combat damage assigned to a creature by a source with deathtouch is
/// considered to be lethal damage for the purposes of determining if a proposed combat damage
/// assignment is valid, regardless of that creature’s toughness. See rules 510.1c–d.
#[must_use]
pub fn r702_2c_deathtouch() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.2/deathtouch");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Definition(terms::LETHAL_DAMAGE),
        change: terms::Change::Allow {
            holder: events::AssignCombatDamage::SOURCE.into(),
            when: events::AssignCombatDamage::AMOUNT.is_amount(card_text::greater_than(0)),
        },
    })]
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_usage() {
        assert_eq!(super::r702_2c_deathtouch().id, super::ID);
        assert_eq!(
            super::r702_2c_deathtouch().abilities(),
            super::abilities(&super::r702_2c_deathtouch())
        );
    }
}

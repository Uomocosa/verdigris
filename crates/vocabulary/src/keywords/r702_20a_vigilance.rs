use crate::prelude::*;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[must_use]
pub fn vigilance() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.20/vigilance");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.doesnt(tap()).when_caused_by(attack())]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use super::vigilance;

    #[test]
    fn vigilance_ability_matches_its_definition() {
        assert_eq!(vigilance().id, terms::KeywordId("702.20/vigilance"));
        assert_eq!(
            vigilance().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Tap>(),
                change: terms::Change::Skip {
                    when: logic::Condition::CausedBy(events::Attack::ID),
                },
            })]
        );
    }
}

use crate::prelude::*;

/// 702.20a
///
/// Vigilance is a static ability that modifies the rules for the declare attackers step.
#[keyword("702.20/vigilance", redundant)]
pub fn vigilance() -> logic::Keyword {
    THIS.doesnt(tap()).when_caused_by(attack())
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

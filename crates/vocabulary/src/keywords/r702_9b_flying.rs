use crate::keywords;
use crate::prelude::*;

/// 702.9b
///
/// A creature with flying can’t be blocked except by creatures with flying and/or reach. A creature
/// with flying can block a creature with or without flying. (See rule 509, “Declare Blockers Step,”
/// and rule 702.17, “Reach.”)
#[must_use]
pub fn flying() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.9/flying");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.9b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .except_by(creature() & (with(flying()) | with(keywords::reach())))
            .per(BLOCKERS),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::BLOCKERS;
    use super::flying;

    #[test]
    fn flying_ability_matches_its_definition() {
        assert_eq!(flying().id, terms::KeywordId("702.9/flying"));
        assert_eq!(
            flying().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: BLOCKERS.restriction(
                        !(!(card_text::creature()
                            & (card_text::with(flying())
                                | card_text::with(crate::keywords::reach())))
                        .of(events::DeclareBlocker::BLOCKER))
                    ),
                },
            })]
        );
    }
}

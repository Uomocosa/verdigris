use crate::prelude::*;

/// 702.31b
///
/// A creature with horsemanship can’t be blocked by creatures without horsemanship. A creature
/// with horsemanship can block a creature with or without horsemanship. (See rule 509, “Declare
/// Blockers Step.”)
#[must_use]
pub fn horsemanship() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.31/horsemanship");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.31b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked()).except_by(creature() & with(horsemanship())).per(BLOCKERS)
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::BLOCKERS;
    use super::horsemanship;

    #[test]
    fn horsemanship_ability_matches_its_definition() {
        assert_eq!(horsemanship().id, terms::KeywordId("702.31/horsemanship"));
        assert_eq!(
            horsemanship().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: BLOCKERS.restriction(
                        !(!(card_text::creature() & card_text::with(horsemanship()))
                            .of(events::DeclareBlocker::BLOCKER))
                    ),
                },
            })]
        );
    }
}

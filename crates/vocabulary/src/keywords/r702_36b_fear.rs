use crate::prelude::*;

/// 702.36b
///
/// A creature with fear can’t be blocked except by artifact creatures and/or black creatures. (See
/// rule 509, “Declare Blockers Step.”)
#[must_use]
pub fn fear() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.36/fear");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.36b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked()).except_by(creature() & (artifact() | black())).per(BLOCKERS)
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::BLOCKERS;
    use super::fear;

    #[test]
    fn fear_ability_matches_its_definition() {
        assert_eq!(fear().id, terms::KeywordId("702.36/fear"));
        assert_eq!(
            fear().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: BLOCKERS.restriction(
                        !(!((card_text::creature()
                            & (card_text::artifact() | card_text::black()))
                        .of(events::DeclareBlocker::BLOCKER)))
                    ),
                },
            })]
        );
    }
}

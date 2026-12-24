use crate::prelude::*;

/// 702.13b
///
/// A creature with intimidate can’t be blocked except by artifact creatures and/or creatures that
/// share a color with it. (See rule 509, “Declare Blockers Step.”)
///
/// # Restates
///
/// 702.13a Intimidate is an evasion ability.
///
/// 702.13c Multiple instances of intimidate on the same creature are redundant.
#[must_use]
pub fn intimidate() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.13/intimidate");
pub const BLOCKERS: logic::RestrictionId = logic::RestrictionId::rule("702.13b/blockers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .except_by(creature() & (artifact() | sharing_a(COLOR).with(THIS)))
            .per(BLOCKERS),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::constants::COLOR;
    use crate::events;
    use crate::terms;

    use super::BLOCKERS;
    use super::intimidate;

    #[test]
    fn intimidate_ability_matches_its_definition() {
        assert_eq!(intimidate().id, terms::KeywordId("702.13/intimidate"));
        assert_eq!(
            intimidate().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::DeclareBlocker>(),
                change: terms::Change::Restrict {
                    holder: events::DeclareBlocker::ATTACKER.into(),
                    restriction: BLOCKERS.restriction(
                        !(!((card_text::creature()
                            & (card_text::artifact()
                                | card_text::sharing_a(COLOR)
                                    .with(events::DeclareBlocker::ATTACKER)))
                        .of(events::DeclareBlocker::BLOCKER)))
                    ),
                },
            })]
        );
    }
}

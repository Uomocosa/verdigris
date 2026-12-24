use crate::prelude::*;

/// 702.28a
///
/// Shadow is an evasion ability.
///
/// 702.28b
///
/// A creature with shadow can’t be blocked by creatures without shadow, and a creature without
/// shadow can’t be blocked by creatures with shadow. (See rule 509, “Declare Blockers Step.”)
///
/// 702.28c
///
/// Multiple instances of shadow on the same creature are redundant.
#[must_use]
pub fn shadow() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.28/shadow");
pub const CANT_BE_BLOCKED_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/blockers");
pub const CANT_BLOCK_WITHOUT_SHADOW: logic::RestrictionId =
    logic::RestrictionId::rule("702.28b/attackers");

fn abilities() -> Vec<terms::Modification> {
    modifications![
        THIS.cant_be(blocked())
            .by(creature() & !with(shadow()))
            .per(CANT_BE_BLOCKED_WITHOUT_SHADOW),
        THIS.cant(block()).by(creature() & !with(shadow())).per(CANT_BLOCK_WITHOUT_SHADOW),
    ]
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::CANT_BE_BLOCKED_WITHOUT_SHADOW;
    use super::CANT_BLOCK_WITHOUT_SHADOW;
    use super::shadow;

    #[test]
    fn shadow_ability_matches_its_definition() {
        assert_eq!(shadow().id, terms::KeywordId("702.28/shadow"));
        assert_eq!(
            shadow().abilities(),
            vec![
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::ATTACKER.into(),
                        restriction: CANT_BE_BLOCKED_WITHOUT_SHADOW.restriction(
                            !(card_text::creature() & !card_text::with(shadow()))
                                .of(events::DeclareBlocker::BLOCKER)
                        ),
                    },
                }),
                terms::Modification::Rule(terms::RuleChange {
                    target: terms::Target::event::<events::DeclareBlocker>(),
                    change: terms::Change::Restrict {
                        holder: events::DeclareBlocker::BLOCKER.into(),
                        restriction: CANT_BLOCK_WITHOUT_SHADOW.restriction(
                            !(card_text::creature() & !card_text::with(shadow()))
                                .of(events::DeclareBlocker::ATTACKER)
                        ),
                    },
                }),
            ]
        );
    }
}

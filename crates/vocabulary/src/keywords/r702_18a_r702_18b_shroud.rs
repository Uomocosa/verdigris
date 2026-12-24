use crate::prelude::*;

/// 702.18a
///
/// Shroud is a static ability. “Shroud” means “This permanent or player can’t be the target of
/// spells or abilities.”
///
/// 702.18b
///
/// Multiple instances of shroud on the same permanent or player are redundant.
#[must_use]
pub fn shroud() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.18/shroud");
pub const CANT_BE_TARGETED: logic::RestrictionId = logic::RestrictionId::rule("702.18a/shroud");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.cant_be(targeted()).per(CANT_BE_TARGETED)]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::CANT_BE_TARGETED;
    use super::shroud;

    #[test]
    fn shroud_ability_matches_its_definition() {
        assert_eq!(shroud().id, terms::KeywordId("702.18/shroud"));
        assert_eq!(
            shroud().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::BecomeTarget>(),
                change: terms::Change::Restrict {
                    holder: events::BecomeTarget::TARGET.into(),
                    restriction: CANT_BE_TARGETED.restriction(!logic::Condition::True),
                },
            })]
        );
    }
}

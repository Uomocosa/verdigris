use crate::prelude::*;

/// 702.12b
///
/// A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by lethal
/// damage, and they ignore the state-based action that checks for lethal damage (see rule 704.5g).
#[must_use]
pub fn indestructible() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.12/indestructible");
pub const CANT_BE_DESTROYED: logic::RestrictionId =
    logic::RestrictionId::rule("702.12b/indestructible");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.cant_be(destroyed()).per(CANT_BE_DESTROYED)]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::CANT_BE_DESTROYED;
    use super::indestructible;

    #[test]
    fn indestructible_ability_matches_its_definition() {
        assert_eq!(indestructible().id, indestructible().id);
        assert_eq!(
            indestructible().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Destroy>(),
                change: terms::Change::Restrict {
                    holder: events::Destroy::PERMANENT.into(),
                    restriction: CANT_BE_DESTROYED.restriction(!logic::Condition::True),
                },
            })]
        );
    }
}

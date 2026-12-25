use crate::prelude::*;

/// 702.12b
///
/// A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by lethal
/// damage, and they ignore the state-based action that checks for lethal damage (see rule 704.5g).
#[keyword("702.12/indestructible", redundant)]
pub fn indestructible() -> logic::Keyword {
    THIS.cant_be(destroyed()).per(CANT_BE_DESTROYED)
}

pub const CANT_BE_DESTROYED: logic::RestrictionId =
    logic::RestrictionId::rule("702.12b/indestructible");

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

use crate::prelude::*;

/// 702.3a
///
/// Defender is a static ability.
#[must_use]
pub fn defender() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.3/defender");
pub const CANT_ATTACK: logic::RestrictionId = logic::RestrictionId::rule("702.3b/defender");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.cant(attack()).per(CANT_ATTACK)]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::CANT_ATTACK;
    use super::defender;

    #[test]
    fn defender_ability_matches_its_definition() {
        assert_eq!(defender().id, terms::KeywordId("702.3/defender"));
        assert_eq!(
            defender().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Attack>(),
                change: terms::Change::Restrict {
                    holder: events::Attack::ATTACKER.into(),
                    restriction: CANT_ATTACK.restriction(!logic::Condition::True),
                },
            })]
        );
    }
}

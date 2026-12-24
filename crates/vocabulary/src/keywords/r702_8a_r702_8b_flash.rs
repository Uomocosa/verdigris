use crate::prelude::*;

/// 702.8a
///
/// Flash is a static ability that functions in any zone from which you could play the card it’s on.
/// “Flash” means “You may play this card any time you could cast an instant.”
///
/// 702.8b
///
/// Multiple instances of flash on the same object are redundant.
#[must_use]
pub fn flash() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities).redundant()
}

const ID: terms::KeywordId = terms::KeywordId("702.8/flash");

fn abilities() -> Vec<terms::Modification> {
    modifications![THIS.ignores(events::cast::SORCERY_TIMING).when(&casting())]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::terms;

    use super::flash;

    #[test]
    fn flash_ability_matches_its_definition() {
        assert_eq!(flash().id, terms::KeywordId("702.8/flash"));
        assert_eq!(
            flash().abilities(),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::Restriction(events::cast::SORCERY_TIMING),
                change: terms::Change::AsThough {
                    holder: events::Cast::SPELL.into(),
                },
            })]
        );
    }
}

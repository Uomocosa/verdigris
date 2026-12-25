use crate::prelude::*;

/// 702.8a
///
/// Flash is a static ability that functions in any zone from which you could play the card it’s on.
/// “Flash” means “You may play this card any time you could cast an instant.”
///
/// 702.8b
///
/// Multiple instances of flash on the same object are redundant.
#[keyword("702.8/flash", redundant)]
pub fn flash() -> logic::Keyword {
    THIS.ignores(events::cast::SORCERY_TIMING).when(&casting())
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

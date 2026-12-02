use crate::THIS;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::rules;

/// 702.12b A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by
/// lethal damage, and they ignore the state-based action that checks for lethal damage (see rule
/// 704.5g).
#[must_use]
pub fn r702_12b_indestructible() -> keywords::Keyword {
    keywords::Keyword::from_plain(ID, abilities)
}

pub const ID: keywords::KeywordId = keywords::KeywordId("702.12/indestructible");
pub const CANT_BE_DESTROYED: rules::RestrictionId =
    rules::RestrictionId::rule("702.12b/indestructible");

fn abilities() -> Vec<effects::Modification> {
    vec![
        THIS.as_::<events::Destroy>(events::Destroy::PERMANENT)
            .forbid(rules::always())
            .citing(CANT_BE_DESTROYED),
    ]
}

#[cfg(test)]
mod tests {
    use crate::events::Destroy;
    use crate::legality::prelude::*;
    use vocabulary::rules::traits::event::Event;

    use super::CANT_BE_DESTROYED;
    use super::ID;

    const INDESTRUCTIBLE: &str = "702.12/indestructible";

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_12b_indestructible().id, ID);
        assert_eq!(
            super::r702_12b_indestructible().abilities(),
            super::abilities()
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Destroy::ID, C, P, CANT_BE_DESTROYED)
                <- candidate(Destroy::ID, C, P), has_keyword(C, INDESTRUCTIBLE),
                   !waived(Destroy::ID, C, P, CANT_BE_DESTROYED)
        ];
        assert_datalog!(keyword: ID, super::abilities(), datalog_rules);
    }
}

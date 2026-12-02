use crate::THIS;
use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

/// 702.12b
///
/// A permanent with indestructible can’t be destroyed. Such permanents aren’t destroyed by lethal
/// damage, and they ignore the state-based action that checks for lethal damage (see rule 704.5g).
#[must_use]
pub fn r702_12b_indestructible() -> logic::Keyword {
    logic::Keyword::from_plain(ID, abilities)
}

pub const ID: terms::KeywordId = terms::KeywordId("702.12/indestructible");
pub const CANT_BE_DESTROYED: logic::RestrictionId =
    logic::RestrictionId::rule("702.12b/indestructible");

fn abilities(_: &logic::Keyword) -> Vec<terms::Modification> {
    vec![
        THIS.as_::<events::Destroy>(events::Destroy::PERMANENT)
            .forbid(card_text::always())
            .citing(CANT_BE_DESTROYED),
    ]
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        assert_eq!(super::r702_12b_indestructible().id, super::ID);
        assert_eq!(
            super::r702_12b_indestructible().abilities(),
            super::abilities(&super::r702_12b_indestructible())
        );
        assert_eq!(
            super::abilities(&super::r702_12b_indestructible()),
            vec![terms::Modification::Rule(terms::RuleChange {
                target: terms::Target::event::<events::Destroy>(),
                change: terms::Change::Restrict {
                    holder: events::Destroy::PERMANENT.into(),
                    restriction: super::CANT_BE_DESTROYED.restriction(!logic::Condition::True),
                },
            })]
        );
    }
}

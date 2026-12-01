use atomic_delegate_macros::atomic_delegates;

use crate::effects;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuous {
    pub filter: effects::Filter,
    pub modification: effects::Modification,
    pub as_long_as: Option<rules::Condition>,
}

#[atomic_delegates]
impl Continuous {
    #[must_use]
    pub fn as_long_as(self, condition: rules::Condition) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::abilities;
    use crate::cards;
    use crate::effects;
    use crate::rules;
    use crate::statics;
    use crate::terms;

    #[test]
    fn test_usage() {
        let filter = effects::Filter::card_type(cards::CardType::Creature);
        let vigilant =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = statics::all(filter.clone())
            .gain(vigilant.clone())
            .as_long_as(rules::life().of(YOU).is(rules::Value(30).or_more()));
        assert_eq!(ability.filter, filter);
        assert_eq!(
            ability.as_long_as,
            Some(rules::life().of(YOU).is(rules::Value(30).or_more()))
        );
        assert_eq!(
            statics::all(filter.clone()).gain(vigilant),
            abilities::Continuous {
                filter,
                modification: ability.modification,
                as_long_as: None,
            }
        );
    }
}

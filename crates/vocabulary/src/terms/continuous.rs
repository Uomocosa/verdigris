use crate::logic;
use crate::terms;
use atomic_delegate_macros::atomic_delegates;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Continuous {
    pub filter: logic::Filter,
    pub modification: terms::Modification,
    pub as_long_as: Option<logic::Condition>,
}

#[atomic_delegates]
impl Continuous {
    #[must_use]
    pub fn as_long_as(self, condition: logic::Condition) -> Self {}
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::logic;

    use crate::YOU;

    #[test]
    fn test_usage() {
        let filter = logic::Filter::card_type(terms::CardType::Creature);
        let vigilant =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = card_text::all(filter.clone())
            .gain(vigilant.clone())
            .as_long_as(card_text::life().of(YOU).is(terms::Value(30).or_more()));
        assert_eq!(ability.filter, filter);
        assert_eq!(
            ability.as_long_as,
            Some(card_text::life().of(YOU).is(terms::Value(30).or_more()))
        );
        assert_eq!(
            card_text::all(filter.clone()).gain(vigilant),
            terms::Continuous {
                filter,
                modification: ability.modification,
                as_long_as: None,
            }
        );
    }
}

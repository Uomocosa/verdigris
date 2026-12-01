use crate::logic;
use crate::terms;

pub fn as_long_as(ability: terms::Continuous, condition: logic::Condition) -> terms::Continuous {
    terms::Continuous {
        as_long_as: Some(condition),
        ..ability
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::terms;

    use crate::logic;

    use crate::YOU;

    use super::as_long_as;

    #[test]
    fn test_usage() {
        let keyword =
            logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = as_long_as(
            card_text::all(logic::Filter::card_type(terms::CardType::Creature)).gain(keyword),
            card_text::life().of(YOU).is(terms::Value(30).or_more()),
        );
        assert_eq!(
            ability.as_long_as,
            Some(card_text::life().of(YOU).is(terms::Value(30).or_more()))
        );
        assert_eq!(
            ability.filter,
            logic::Filter::card_type(terms::CardType::Creature)
        );
    }
}

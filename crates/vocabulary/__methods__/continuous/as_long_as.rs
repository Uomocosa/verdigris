use crate::rules;
use crate::terms;

pub fn as_long_as(ability: terms::Continuous, condition: rules::Condition) -> terms::Continuous {
    terms::Continuous {
        as_long_as: Some(condition),
        ..ability
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::YOU;
    use crate::cards;
    use crate::effects;
    use crate::rules;
    use crate::terms;

    use super::as_long_as;

    #[test]
    fn test_usage() {
        let keyword =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = as_long_as(
            card_text::all(effects::Filter::card_type(cards::CardType::Creature)).gain(keyword),
            rules::life().of(YOU).is(rules::Value(30).or_more()),
        );
        assert_eq!(
            ability.as_long_as,
            Some(rules::life().of(YOU).is(rules::Value(30).or_more()))
        );
        assert_eq!(
            ability.filter,
            effects::Filter::card_type(cards::CardType::Creature)
        );
    }
}

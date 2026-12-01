use crate::abilities;
use crate::rules;

pub fn as_long_as(
    ability: abilities::Continuous,
    condition: rules::Condition,
) -> abilities::Continuous {
    abilities::Continuous {
        as_long_as: Some(condition),
        ..ability
    }
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::cards;
    use crate::effects;
    use crate::rules;
    use crate::statics;
    use crate::terms;

    use super::as_long_as;

    #[test]
    fn test_usage() {
        let keyword =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = as_long_as(
            statics::all(effects::Filter::card_type(cards::CardType::Creature)).gain(keyword),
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

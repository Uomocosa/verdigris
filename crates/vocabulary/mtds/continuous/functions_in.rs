use crate::terms;

pub fn functions_in(
    ability: terms::Continuous,
    zone: impl Into<terms::ZoneName>,
) -> terms::Continuous {
    terms::Continuous {
        functions_in: Some(zone.into()),
        ..ability
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::card_text;
    use crate::logic;
    use crate::terms;

    use super::functions_in;

    #[test]
    fn test_usage() {
        let keyword = logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), Vec::new);
        let ability = functions_in(
            card_text::all(logic::Filter::card_type(terms::CardType::Creature)).gain(keyword),
            GRAVEYARD,
        );
        assert_eq!(ability.functions_in, Some(terms::ZoneName::Graveyard));
        assert_eq!(
            ability.filter,
            logic::Filter::card_type(terms::CardType::Creature)
        );
    }
}

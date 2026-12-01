use crate::logic;
use crate::terms;

pub fn gain(all: &terms::All, keyword: logic::Keyword) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: terms::Modification::Characteristic(terms::Layered::GainKeyword(keyword)),
    }
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use crate::card_text;

    use crate::creature;

    use super::gain;

    #[test]
    fn test_usage() {
        let keyword =
            logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = gain(&card_text::all(creature()), keyword.clone());
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::GainKeyword(keyword))
        );
    }
}

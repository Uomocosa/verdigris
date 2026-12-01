use crate::effects;
use crate::terms;

pub fn lose(all: &terms::All, keyword: terms::Keyword) -> terms::Continuous {
    terms::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Characteristic(effects::Layered::LoseKeyword(keyword)),
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;

    use crate::creature;
    use crate::effects;
    use crate::terms;

    use super::lose;

    #[test]
    fn test_usage() {
        let keyword = terms::Keyword::from_plain(terms::KeywordId("test/flying"), |_| Vec::new());
        let ability = lose(&card_text::all(creature()), keyword.clone());
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::LoseKeyword(keyword))
        );
    }
}

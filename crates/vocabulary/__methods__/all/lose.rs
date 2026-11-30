use crate::abilities;
use crate::effects;
use crate::keywords;
use crate::statics;

pub fn lose(all: &statics::All, keyword: keywords::Keyword) -> abilities::Continuous {
    abilities::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Characteristic(effects::Layered::LoseKeyword(keyword)),
    }
}

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::effects;
    use crate::keywords;
    use crate::statics;

    use super::lose;

    #[test]
    fn test_usage() {
        let keyword =
            keywords::Keyword::from_plain(keywords::KeywordId("test/flying"), |_| Vec::new());
        let ability = lose(&statics::all(creature()), keyword.clone());
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::LoseKeyword(keyword))
        );
    }
}

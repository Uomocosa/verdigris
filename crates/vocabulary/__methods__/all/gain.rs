use crate::abilities;
use crate::effects;
use crate::statics;
use crate::terms;

pub fn gain(all: &statics::All, keyword: terms::Keyword) -> abilities::Continuous {
    abilities::Continuous {
        filter: all.into(),
        as_long_as: None,
        modification: effects::Modification::Characteristic(effects::Layered::GainKeyword(keyword)),
    }
}

#[cfg(test)]
mod tests {
    use crate::creature;
    use crate::effects;
    use crate::statics;
    use crate::terms;

    use super::gain;

    #[test]
    fn test_usage() {
        let keyword =
            terms::Keyword::from_plain(terms::KeywordId("test/vigilance"), |_| Vec::new());
        let ability = gain(&statics::all(creature()), keyword.clone());
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            effects::Modification::Characteristic(effects::Layered::GainKeyword(keyword))
        );
    }
}

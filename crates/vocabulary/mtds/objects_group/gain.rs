use crate::logic;
use crate::terms;

pub fn gain(all: &logic::ObjectsGroup, ability: impl Into<logic::Ability>) -> terms::Continuous {
    terms::Continuous::new(
        all,
        terms::Modification::Characteristic(ability.into().gain_layered()),
    )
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
        let keyword = logic::Keyword::from_plain(terms::KeywordId("test/vigilance"), Vec::new);
        let ability = gain(&card_text::all(creature()), keyword.clone());
        assert_eq!(ability.filter, creature());
        assert_eq!(
            ability.modification,
            terms::Modification::Characteristic(terms::Layered::GainKeyword(keyword.clone()))
        );
        let continuous = gain(
            &card_text::all(creature()),
            logic::Ability::from(card_text::all(creature()).gain(keyword)),
        );
        assert_eq!(
            continuous.modification,
            terms::Modification::Characteristic(terms::Layered::GainAbilities(vec![
                logic::Ability::from(card_text::all(creature()).gain(logic::Keyword::from_plain(
                    terms::KeywordId("test/vigilance"),
                    Vec::new,
                )))
            ])),
            "613.1f: a static gains any ability, not only a keyword"
        );
    }
}

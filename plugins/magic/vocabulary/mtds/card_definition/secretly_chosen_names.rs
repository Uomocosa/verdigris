use crate::logic;
use crate::terms;

pub fn secretly_chosen_names(
    definition: &logic::CardDefinition,
) -> Option<logic::SecretlyChosenNames> {
    definition.keyword_modifications().into_iter().find_map(|modification| match modification {
        terms::Modification::SecretlyChosenNames(names) => Some((*names).clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    #[test]
    fn test_usage() {
        use crate::COMMAND_ZONE;
        use crate::card_text::secretly_choose_names;

        let conspiracy = cards::conspiracy("Immediate Action").keyword(keywords::hidden_agenda());
        assert_eq!(
            conspiracy.secretly_chosen_names(),
            Some(secretly_choose_names(1).when_put_into(COMMAND_ZONE).face_down()),
            "702.106a: as you put this conspiracy card into the command zone, turn it face down and secretly choose a card name"
        );
        let double = cards::conspiracy("Summoner's Bond").keyword(keywords::double_agenda());
        assert_eq!(
            double.secretly_chosen_names(),
            Some(secretly_choose_names(2).when_put_into(COMMAND_ZONE).face_down()),
            "702.106f: secretly name two different cards rather than one"
        );
        let id_only = cards::conspiracy("Immediate Action").keyword(logic::Keyword::from_plain(
            terms::KeywordId("702.106/hidden-agenda"),
            vec![],
        ));
        assert_eq!(
            id_only.secretly_chosen_names(),
            None,
            "702.106a: the engine reads what hidden agenda wrote (one name, face down, into the command zone), not its id"
        );
    }
}

use crate::logic;
use crate::terms;

pub fn may_be_commander_with(definition: &logic::CardDefinition) -> Vec<logic::MayBeCommanderWith> {
    definition
        .keywords()
        .flat_map(|keyword| keyword.abilities())
        .filter_map(|modification| match modification {
            terms::Modification::MayBeCommanderWith(pair) => Some(*pair),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::creature;
    use crate::keywords;
    use crate::logic;

    use super::may_be_commander_with;

    #[test]
    fn test_usage() {
        let plain =
            logic::CardDefinition::from_enchantment("Grizzly Bears", logic::Mana::default());
        assert_eq!(
            may_be_commander_with(&plain),
            Vec::<logic::MayBeCommanderWith>::new(),
            "702.124h–m: no partner ability, so no second commander is allowed"
        );

        let partnered = plain.clone().keyword(keywords::partner());
        assert_eq!(
            may_be_commander_with(&partnered).len(),
            1,
            "702.124h: partner"
        );
        assert_eq!(
            may_be_commander_with(&partnered)[0],
            logic::MayBeCommanderWith {
                quality: crate::logic::Filter::card_type(crate::terms::CardType::Creature)
                    & crate::logic::Filter::supertype(crate::LEGENDARY)
                    & crate::logic::Filter::has_keyword(crate::terms::KeywordId("702.124/partner")),
                the_other_commander_must_match_too: true,
            },
            "702.124h: each of them has partner, so the other commander is a legendary \
             creature card with partner and must match this card back"
        );

        let background = plain.keyword(keywords::choose_a_background());
        assert!(
            !may_be_commander_with(&background)[0].the_other_commander_must_match_too,
            "702.124k: one of them is this card and the other is a legendary Background; \
             the Background need match nothing back"
        );

        let twice = partnered.keyword(keywords::partner());
        assert_eq!(
            may_be_commander_with(&twice).len(),
            2,
            "702.124g: a card with two partner abilities keeps both qualities"
        );
        let _ = creature();
    }
}

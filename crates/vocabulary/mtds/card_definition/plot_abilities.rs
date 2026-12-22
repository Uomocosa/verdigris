use crate::logic;
use crate::terms;

pub fn plot_abilities(definition: &logic::CardDefinition) -> Vec<terms::PlotAbility> {
    definition
        .keywords()
        .filter_map(|keyword| keyword.params::<terms::PlotAbility>().cloned())
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::card_text::cards;
    use crate::cost;
    use crate::keywords;
    use crate::logic;
    use crate::terms;

    use super::plot_abilities;

    #[test]
    fn test_usage() {
        let plain = cards::creature(
            "Grizzly Bears",
            logic::Cost::default(),
            terms::PowerToughness {
                power: 2,
                toughness: 2,
            },
        );
        assert_eq!(plot_abilities(&plain), Vec::new());
        let with_plot = plain.keyword(keywords::plot(cost![3, U]));
        let abilities = plot_abilities(&with_plot);
        assert_eq!(abilities.len(), 1);
        assert_eq!(abilities[0].id, terms::KeywordId("702.170a/plot"));
        assert_eq!(abilities[0].plot_cost, cost![3, U]);
        assert_eq!(abilities[0].cast.from, terms::ZoneName::Exile);
        assert_eq!(abilities[0].cast.mana, logic::Cost::default());
    }
}

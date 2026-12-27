use crate::logic;
use crate::terms;

pub fn plot_abilities(definition: &logic::CardDefinition) -> Vec<terms::PlotAbility> {
    definition
        .keywords()
        .filter(|keyword| keyword.id == terms::KeywordId("702.170a/plot"))
        .filter_map(|keyword| {
            let (plot_cost,) = *keyword.params::<(logic::Mana,)>()?;
            let cast = keyword.alternative_cost()?;
            Some(terms::PlotAbility {
                id: keyword.id,
                plot_cost,
                cast,
            })
        })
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
            logic::Mana::default(),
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
        assert_eq!(abilities[0].cast.from, Some(terms::ZoneName::Exile));
        assert_eq!(abilities[0].cast.pay.mana, logic::Mana::default());
        assert_eq!(abilities[0].cast.id, terms::KeywordId("702.170a/plot"));
        assert!(abilities[0].cast.condition.is_some());
    }
}

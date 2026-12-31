use crate::logic;
use crate::terms;

pub fn group_by<F: Fn(&terms::Card, &terms::Card) -> bool>(
    all: &logic::All,
    same: F,
) -> logic::Groups {
    let mut groups: Vec<Vec<terms::Card>> = Vec::new();
    for card in &all.cards {
        if let Some(group) =
            groups.iter_mut().find(|group| group.first().is_some_and(|first| same(first, card)))
        {
            group.push(card.clone());
        } else {
            groups.push(vec![card.clone()]);
        }
    }
    logic::Groups { groups }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::All;
    use crate::terms::{Card, CardName, Name, PlayerId};

    use super::group_by;

    #[test]
    fn test_usage() {
        let controller = PlayerId(Entity::from_bits(9));
        let card = |bits: u64, name: &str| {
            Card::new(
                Entity::from_bits(bits),
                Name {
                    names: vec![CardName::from(name)],
                },
                controller,
                None,
            )
        };
        let cards = All {
            cards: vec![card(1, "a"), card(2, "b"), card(3, "a")],
        };
        let groups = group_by(&cards, |a, b| a.name() == b.name());
        assert_eq!(
            groups.groups.len(),
            2,
            "all the cards are grouped, not only neighbours"
        );
        assert_eq!(
            groups.groups.first().map_or(0, Vec::len),
            2,
            "the third card joins the first group"
        );
    }
}

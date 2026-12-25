use bevy::prelude::Entity;

use crate::rules;

pub fn shuffle(rng: &mut rules::GameRng, cards: &mut [Entity]) {
    for i in (1..cards.len()).rev() {
        let j = rng.next_below(i.saturating_add(1));
        cards.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::rules;

    #[test]
    fn test_usage() {
        let cards: Vec<Entity> = (1..=4).filter_map(Entity::from_raw_u32).collect();
        let mut shuffled = cards.clone();
        rules::GameRng::seeded(7).shuffle(&mut shuffled);
        let mut again = cards.clone();
        rules::GameRng::seeded(7).shuffle(&mut again);
        assert_eq!(
            shuffled, again,
            "701.24a: the same seed gives the same order"
        );
        let mut expected = cards;
        expected.sort();
        shuffled.sort();
        assert_eq!(shuffled, expected, "701.24a: a shuffle keeps every card");
    }
}

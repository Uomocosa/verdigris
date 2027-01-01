use bevy::prelude::Entity;

use crate::game::Game;
use magic_vocabulary::logic::{All, Filter};
use magic_vocabulary::terms;

pub fn all(game: &Game, filter: Filter) -> All {
    let condition: magic_vocabulary::logic::Condition = filter.into();
    let mut found = Vec::new();
    for permanent in &game.permanents {
        if Game::holds(permanent, &condition) {
            let entity = Entity::from_bits(u64::from(permanent.handle));
            let names = if permanent.face_down {
                Vec::new()
            } else {
                permanent.names.iter().filter(|name| !name.is_empty()).cloned().collect()
            };
            found.push(terms::Card::new(
                entity,
                terms::Name { names },
                terms::PlayerId(Entity::from_bits(u64::from(permanent.controller))),
                permanent.world_since,
            ));
        }
    }
    All { cards: found }
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text::{permanent, toughness};
    use magic_vocabulary::prelude::{LEGENDARY, at_most};
    use magic_vocabulary::terms::{CardName, CardType, Supertype};

    use crate::basic::structs::Permanent;
    use crate::game::Game;

    use super::all;

    #[test]
    fn test_usage() {
        let legendary = Permanent {
            handle: 10,
            names: vec![CardName::from("Isamaru, Hound of Konda")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Creature],
            supertypes: vec![Supertype::Legendary],
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: Some(2),
            toughness: Some(2),
            loyalty: None,
            world_since: None,
        };
        let bears = Permanent {
            handle: 11,
            names: vec![CardName::from("Grizzly Bears")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Creature],
            supertypes: Vec::new(),
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: Some(2),
            toughness: Some(0),
            loyalty: None,
            world_since: None,
        };
        let beleren = Permanent {
            handle: 12,
            names: vec![CardName::from("Space Beleren")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Planeswalker],
            supertypes: Vec::new(),
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: None,
            toughness: None,
            loyalty: Some(0),
            world_since: None,
        };
        let game = Game {
            permanents: vec![legendary, bears, beleren],
            ..Game::default()
        };
        assert_eq!(all(&game, permanent()).len(), 3);
        assert_eq!(
            all(
                &game,
                magic_vocabulary::card_text::planeswalker()
                    & magic_vocabulary::card_text::loyalty()
                        .is(magic_vocabulary::card_text::exactly(0))
            )
            .len(),
            1,
            "306.5: a non-planeswalker has no loyalty to be exactly 0"
        );
        let legends = all(&game, permanent() & LEGENDARY);
        assert_eq!(legends.len(), 1);
        assert_eq!(legends.first().map(|card| card.name().names.len()), Some(1));
        assert_eq!(
            all(
                &game,
                magic_vocabulary::card_text::creature() & toughness().is(at_most(0))
            )
            .len(),
            1
        );
    }
}

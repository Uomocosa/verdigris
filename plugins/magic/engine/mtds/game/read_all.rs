use magic_vocabulary::logic::{ComponentRef, Condition, Filter};
use verdigris_plugin::ReadError;

use crate::basic::structs::ObjectSnapshot;
use crate::game::Game;

pub fn read_all(game: &Game, filter: &Filter) -> Result<Vec<ObjectSnapshot>, ReadError> {
    if let Some(reads) = game.reads {
        return reads.read_all(filter);
    }
    let condition: Condition = filter.clone().into();
    let mut pending = vec![&condition];
    while let Some(current) = pending.pop() {
        match current {
            Condition::Has(component)
                if *component == ComponentRef::of::<magic_vocabulary::terms::Tapped>() =>
            {
                return Err(ReadError::UnsupportedFilter(format!("{filter:?}")));
            }
            Condition::All(children) | Condition::Any(children) => {
                pending.extend(children.iter());
            }
            Condition::Not(child) => pending.push(child),
            _ => {}
        }
    }
    Ok(game
        .permanents
        .iter()
        .filter(|permanent| Game::holds(permanent, &condition))
        .map(|permanent| ObjectSnapshot {
            handle: permanent.handle,
            toughness: permanent.toughness,
            tapped: false,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use magic_vocabulary::card_text::tapped;
    use magic_vocabulary::prelude::creature;
    use magic_vocabulary::terms::CardType;

    use crate::basic::structs::Permanent;
    use crate::game::Game;

    use super::read_all;

    #[test]
    fn test_usage() {
        let game = Game {
            permanents: vec![Permanent {
                handle: 10,
                names: Vec::new(),
                controller: 1,
                owner: 1,
                face_down: false,
                types: vec![CardType::Creature],
                supertypes: Vec::new(),
                subtypes: Vec::new(),
                colors: Vec::new(),
                keywords: Vec::new(),
                power: Some(2),
                toughness: Some(2),
                loyalty: None,
                world_since: None,
            }],
            ..Game::default()
        };
        let creatures = read_all(&game, &creature()).unwrap();
        assert_eq!(creatures.len(), 1);
        assert_eq!(creatures.first().map(|creature| creature.handle), Some(10));
        assert!(read_all(&game, &tapped()).is_err());
        assert!(read_all(&game, &(!tapped())).is_err());
    }
}

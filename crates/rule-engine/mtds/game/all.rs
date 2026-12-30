use vocabulary::logic::{Condition, Filter};
use vocabulary::terms;

use vocabulary::logic::All;
use vocabulary::terms::Card;

use crate::Game;

pub fn all(game: &Game, filter: Filter) -> All {
    let filter: Condition = filter.into();
    let mut found = Vec::new();
    for (entity, controller, definition, effective_pt, face_down) in game.permanents.iter() {
        let face_down = face_down.is_some();
        let toughness = effective_pt.map(|pt| pt.toughness);
        let power = effective_pt.map(|pt| pt.power);
        if Game::holds_condition(&filter, definition, face_down, power, toughness) {
            let names = if face_down {
                Vec::new()
            } else if definition.is_split() {
                definition.names().into_iter().cloned().collect()
            } else {
                vec![definition.name.clone()]
            };
            let names: Vec<terms::CardName> =
                names.into_iter().filter(|name| !name.is_empty()).collect();
            found.push(Card::new(entity, terms::Name { names }, **controller));
        }
    }
    All { cards: found }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::Game;
    use crate::testing::*;
    use vocabulary::card_text::{creature, permanent};

    use super::all;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([ISAMARU_HOUND_OF_KONDA, GRIZZLY_BEARS]), P2]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |game: Game| {
                assert_eq!(all(&game, permanent()).len(), 2);
                assert_eq!(
                    all(
                        &game,
                        permanent() & vocabulary::logic::Filter::supertype(vocabulary::LEGENDARY)
                    )
                    .len(),
                    1
                );
                assert_eq!(all(&game, creature()).len(), 2);
                let legendary = all(
                    &game,
                    permanent() & vocabulary::logic::Filter::supertype(vocabulary::LEGENDARY),
                );
                let isamaru = legendary.first().expect("the legendary permanent");
                assert_eq!(isamaru.controller(), p1.id);
                assert_eq!(
                    isamaru.name(),
                    vocabulary::terms::Name {
                        names: vec![vocabulary::terms::CardName::from("Isamaru, Hound of Konda")],
                    }
                );
            })
            .unwrap();
        Ok(())
    }
}

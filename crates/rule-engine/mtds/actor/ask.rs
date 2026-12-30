use std::collections::BTreeSet;

use bevy::prelude::Entity;
use vocabulary::terms::ChoiceId;

use crate::actions;
use crate::players;
use crate::sdk::{Actor, Waiting};

pub fn ask(actor: &mut Actor, waiting: &Waiting, choice_id: ChoiceId) {
    actor.asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
        id: choice_id,
        player: players::PlayerId(Entity::from_bits(*waiting.player)),
        source: None,
        among: actions::Candidates::Fixed(
            waiting.among.iter().map(|card| Entity::from_bits(**card)).collect::<BTreeSet<_>>(),
        ),
        count: actions::Count::exactly(waiting.count),
        ordered: false,
    })));
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::HAND;
    use crate::LEGEND;
    use crate::actions;
    use crate::sdk;
    use crate::sdk::{CardId, PlayerId, Waiting};
    use crate::testing::*;

    use super::ask;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let waiting = Waiting {
            player: PlayerId(p1.id.to_bits()),
            count: 1,
            among: vec![CardId(object.to_bits())],
        };
        let waiting_arg = waiting.clone();
        game.app
            .world_mut()
            .run_system_once(move |mut actor: sdk::Actor| ask(&mut actor, &waiting, LEGEND))
            .unwrap();
        assert_eq!(waiting_arg.among.len(), 1);
        game.app
            .world_mut()
            .run_system_once(move |mut asks: MessageReader<actions::Ask>| {
                let asked: Vec<_> = asks.read().collect();
                assert_eq!(asked.len(), 1);
            })
            .unwrap();
        Ok(())
    }
}

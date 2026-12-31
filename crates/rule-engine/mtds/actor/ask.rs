use std::collections::BTreeSet;

use crate::actions;
use crate::plugins::{Actor, PendingQuestion};
use bevy::prelude::Entity;

pub fn ask(actor: &mut Actor, question: &PendingQuestion) {
    actor.asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
        id: question.id,
        player: question.player,
        source: None,
        among: actions::Candidates::Fixed(
            question.among.iter().copied().collect::<BTreeSet<Entity>>(),
        ),
        count: actions::Count::exactly(question.count),
        ordered: false,
    })));
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::HAND;
    use crate::actions;
    use crate::players;
    use crate::plugins::{Actor, PendingQuestion};
    use crate::testing::*;

    use super::ask;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let question = PendingQuestion {
            id: magic_vocabulary::terms::ChoiceId("test/choice"),
            player: p1.id,
            count: 1,
            among: vec![object],
        };
        let question_arg = question.clone();
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| ask(&mut actor, &question))
            .unwrap();
        assert_eq!(question_arg.among.len(), 1);
        game.app
            .world_mut()
            .run_system_once(move |mut asks: MessageReader<actions::Ask>| {
                assert_eq!(asks.read().count(), 1);
            })
            .unwrap();
        let _: players::PlayerId = p1.id;
        Ok(())
    }
}

use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{MessageWriter, ResMut};
use vocabulary::terms::ChoiceId;

use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::rules;
use crate::sdk;
use crate::zones;

#[derive(SystemParam)]
pub struct Actor<'w, 's> {
    pub moves: zones::MoveAnnouncer<'w, 's>,
    pub asks: MessageWriter<'w, actions::Ask>,
    pub performed: ResMut<'w, StateBasedActionsPerformed>,
}

#[atomic_delegates]
impl Actor<'_, '_> {
    pub fn execute(&mut self, outcome: &sdk::Outcome, cause: rules::EventId) {}

    pub fn ask(&mut self, waiting: &sdk::Waiting, choice_id: ChoiceId) {}
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Entity, MessageReader};

    use crate::Attempt;
    use crate::HAND;
    use crate::LEGEND;
    use crate::events;
    use crate::rules;
    use crate::sdk;
    use crate::sdk::{Action, CardId, Outcome, Waiting};
    use crate::testing::*;

    use super::Actor;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let object: Entity = *bears;
        let outcome = Outcome {
            actions: vec![Action::PutIntoZone {
                card: CardId(object.to_bits()),
                zone: crate::sdk::Destination::Graveyard,
            }],
        };
        let cause = rules::EventId("701.17a/mill");
        game.app
            .world_mut()
            .run_system_once(move |mut actor: Actor| {
                actor.execute(&outcome, cause);
                actor.ask(
                    &Waiting {
                        player: sdk::PlayerId(p1.id.to_bits()),
                        count: 1,
                        among: vec![CardId(object.to_bits())],
                    },
                    LEGEND,
                );
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut moves: MessageReader<Attempt<events::MoveToZone>>| {
                    assert!(moves.read().any(|move_| move_.object == object));
                },
            )
            .unwrap();
        Ok(())
    }
}

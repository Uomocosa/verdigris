use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{MessageReader, MessageWriter};

use crate::Did;
use crate::Resolve;
use crate::sdk;
use crate::sdk::{Actor, EventRule, ViewSource};

pub fn events<E: sdk::traits::plain_event::PlainEvent>(
    rule: EventRule,
) -> ScheduleConfigs<ScheduleSystem> {
    (
        move |resolves: MessageReader<Resolve<E::Engine>>,
              source: ViewSource,
              actor: Actor,
              did: MessageWriter<Did<E::Engine>>| {
            sdk::bevy_systems::run_events::run_events::<E>(rule, resolves, &source, actor, did);
        },
    )
        .chain()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{Chain, ScheduleConfigs};

    use crate::sdk::{Events, GameView, MillInstruction, Outcome};

    use super::events;

    #[test]
    fn test_usage() {
        fn mill_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        let configs = events::<MillInstruction>(mill_rule);
        let ScheduleConfigs::Configs {
            configs, metadata, ..
        } = configs
        else {
            panic!("events returns a group of systems");
        };
        assert_eq!(configs.len(), 1);
        assert!(matches!(metadata, Chain::Chained(_)));
    }
}

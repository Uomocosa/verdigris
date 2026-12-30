use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::ScheduleSystem;
use vocabulary::terms::ChoiceId;

use crate::rules;
use crate::sdk;
use crate::sdk::{EventRule, StateBasedRule};

pub struct Adapter;

#[atomic_delegates]
impl Adapter {
    pub fn events<E: sdk::traits::plain_event::PlainEvent>(
        rule: EventRule,
    ) -> ScheduleConfigs<ScheduleSystem> {
    }

    pub fn state_based(
        rule: StateBasedRule,
        choice_id: ChoiceId,
        cause: rules::EventId,
    ) -> ScheduleConfigs<ScheduleSystem> {
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleConfigs;

    use crate::LEGEND;
    use crate::rules;
    use crate::sdk::{Adapter, Events, GameView, MillInstruction, Outcome, PlayerId, Waiting};

    #[test]
    fn test_usage() {
        fn mill_rule(_game: &GameView, _events: &Events) -> Outcome {
            Outcome::nothing()
        }
        fn legend_rule(_game: &GameView, player: PlayerId) -> Result<Outcome, Waiting> {
            Err(Waiting {
                player,
                count: 1,
                among: Vec::new(),
            })
        }
        assert!(matches!(
            Adapter::events::<MillInstruction>(mill_rule),
            ScheduleConfigs::Configs { .. }
        ));
        assert!(matches!(
            Adapter::state_based(legend_rule, LEGEND, rules::EventId("704.5j/legend-rule")),
            ScheduleConfigs::Configs { .. }
        ));
    }
}

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Local, MessageReader};
use vocabulary::terms::ChoiceId;

use crate::actions;
use crate::rules;
use crate::sdk;
use crate::sdk::{Actor, Answer, StateBasedRule, ViewSource, Waiting};

pub fn state_based(
    rule: StateBasedRule,
    choice_id: ChoiceId,
    cause: rules::EventId,
) -> ScheduleConfigs<ScheduleSystem> {
    (
        move |answers: MessageReader<actions::Answered>,
              source: ViewSource,
              actor: Actor,
              stored: Local<Vec<Answer>>,
              asked: Local<Vec<Waiting>>| {
            sdk::bevy_systems::run_state_based::run_state_based(
                rule, choice_id, cause, answers, &source, actor, stored, asked,
            );
        },
    )
        .chain()
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{Chain, ScheduleConfigs};

    use crate::LEGEND;
    use crate::rules;
    use crate::sdk::{GameView, Outcome, PlayerId, Waiting};

    use super::state_based;

    #[test]
    fn test_usage() {
        fn legend_rule(_game: &GameView, player: PlayerId) -> Result<Outcome, Waiting> {
            Err(Waiting {
                player,
                count: 1,
                among: Vec::new(),
            })
        }
        let configs = state_based(legend_rule, LEGEND, rules::EventId("704.5j/legend-rule"));
        let ScheduleConfigs::Configs {
            configs, metadata, ..
        } = configs
        else {
            panic!("state_based returns a group of systems");
        };
        assert_eq!(configs.len(), 1);
        assert!(matches!(metadata, Chain::Chained(_)));
    }
}

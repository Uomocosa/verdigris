use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, In, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::StateBasedActions;
use crate::events;
use crate::rules;
use crate::sdk;
use crate::sdk::traits::into_outcome::IntoOutcome;

pub fn replace<S, Out, Marker>(rules: &mut sdk::PluginRules, id: &str, system: S)
where
    S: IntoSystem<(), Out, Marker> + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let id = id.to_owned();
    rules.changes.push(sdk::PluginChange::Replace {
        id: id.clone(),
        apply: Box::new(move |app: &mut App| match id.as_str() {
            "701.17a" => {
                app.add_systems(
                    Update,
                    system
                        .pipe(sdk::bevy_systems::carry_events::carry_events::<events::Mill, Out>)
                        .in_set(Rule("701.17a")),
                );
            }
            "704.5j" => {
                app.add_systems(
                    StateBasedActions,
                    system
                        .pipe(move |In(out): In<Out>, mut actor: sdk::Actor| {
                            actor.carry_outcome(
                                out.into_outcome(),
                                rules::EventId("704.5j/legend-rule"),
                            );
                        })
                        .in_set(Rule("704.5j")),
                );
            }
            "704.5f" => {
                app.add_systems(
                    StateBasedActions,
                    system
                        .pipe(move |In(out): In<Out>, mut actor: sdk::Actor| {
                            actor.carry_outcome(
                                out.into_outcome(),
                                rules::EventId("704.5f/zero-toughness"),
                            );
                        })
                        .in_set(Rule("704.5f")),
                );
            }
            "704.5a" => {
                app.add_systems(
                    StateBasedActions,
                    system
                        .pipe(sdk::bevy_systems::carry_state_based::carry_state_based::<Out>)
                        .in_set(Rule("704.5a")),
                );
            }
            _ => {
                app.add_systems(
                    Update,
                    system
                        .pipe(sdk::bevy_systems::carry_state_based::carry_state_based::<Out>)
                        .in_set(Rule("121.1")),
                );
            }
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::sdk::{Events, PluginRules};
    use magic_vocabulary::logic::Outcome;

    use super::replace;

    #[test]
    fn test_usage() {
        fn mill_rule(_events: Events) -> Outcome {
            Outcome::nothing()
        }
        let mut rules = PluginRules::default();
        replace(&mut rules, "701.17a", mill_rule);
        assert_eq!(rules.changes.len(), 1);
    }
}

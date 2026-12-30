use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, In, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::SettleEvents;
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
    let placement = sdk::RulePlacement::of(id);
    rules.changes.push(sdk::PluginChange::Replace {
        id: id.to_owned(),
        apply: Box::new(move |app: &mut App| {
            let Some(placement) = placement else {
                return;
            };
            match placement.carry {
                sdk::RuleCarry::Mill => {
                    if placement.schedule == sdk::RuleSchedule::Update {
                        app.add_systems(
                            Update,
                            system
                                .pipe(
                                    sdk::bevy_systems::carry_events::carry_events::<
                                        events::Mill,
                                        Out,
                                    >,
                                )
                                .in_set(Rule(placement.id)),
                        );
                    }
                }
                sdk::RuleCarry::StateBased(cause) => {
                    let carried = system.pipe(move |In(out): In<Out>, mut actor: sdk::Actor| {
                        actor.carry_outcome(out.into_outcome(), rules::EventId(cause));
                    });
                    match placement.schedule {
                        sdk::RuleSchedule::Update => {
                            app.add_systems(Update, carried.in_set(Rule(placement.id)));
                        }
                        sdk::RuleSchedule::StateBasedActions => {
                            app.add_systems(StateBasedActions, carried.in_set(Rule(placement.id)));
                        }
                        sdk::RuleSchedule::SettleEvents => {
                            app.add_systems(SettleEvents, carried.in_set(Rule(placement.id)));
                        }
                    }
                }
                sdk::RuleCarry::Generic => match placement.schedule {
                    sdk::RuleSchedule::Update => {
                        app.add_systems(
                            Update,
                            system
                                .pipe(
                                    sdk::bevy_systems::carry_state_based::carry_state_based::<Out>,
                                )
                                .in_set(Rule(placement.id)),
                        );
                    }
                    sdk::RuleSchedule::StateBasedActions => {
                        app.add_systems(
                            StateBasedActions,
                            system
                                .pipe(
                                    sdk::bevy_systems::carry_state_based::carry_state_based::<Out>,
                                )
                                .in_set(Rule(placement.id)),
                        );
                    }
                    sdk::RuleSchedule::SettleEvents => {
                        app.add_systems(
                            SettleEvents,
                            system
                                .pipe(
                                    sdk::bevy_systems::carry_state_based::carry_state_based::<Out>,
                                )
                                .in_set(Rule(placement.id)),
                        );
                    }
                },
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

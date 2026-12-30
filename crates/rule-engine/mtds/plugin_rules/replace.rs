use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, In};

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
            let Some((set, schedule)) = placement.places.first().copied() else {
                return;
            };
            match placement.carry {
                sdk::RuleCarry::Performed(event) => {
                    sdk::PluginRules::carry_performed(app, schedule, set, system, event);
                }
                sdk::RuleCarry::Generic => {
                    sdk::PluginRules::add_to_schedule(
                        app,
                        schedule,
                        system.pipe(sdk::bevy_systems::carry_state_based::carry_state_based::<Out>),
                        set,
                    );
                }
                sdk::RuleCarry::StateBased(cause) => {
                    let carried = system.pipe(move |In(out): In<Out>, mut actor: sdk::Actor| {
                        actor.carry_outcome(out.into_outcome(), rules::EventId(cause));
                    });
                    sdk::PluginRules::add_to_schedule(app, schedule, carried, set);
                }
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

use bevy::ecs::system::IntoSystem;
use bevy::prelude::{App, In};

use crate::plugins;
use crate::plugins::traits::into_outcome::IntoOutcome;
use crate::rules;

pub fn replace<S, Out, Marker>(rules: &mut plugins::PluginRules, id: &str, system: S)
where
    S: IntoSystem<(), Out, Marker> + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let placement = plugins::RulePlacement::of(id);
    rules.changes.push(plugins::PluginChange::Replace {
        id: id.to_owned(),
        apply: Box::new(move |app: &mut App| {
            let Some(placement) = placement else {
                return;
            };
            let Some((set, schedule)) = placement.places.first().copied() else {
                return;
            };
            match placement.carry {
                plugins::RuleCarry::Performed(event) => {
                    plugins::PluginRules::carry_performed(app, schedule, set, system, event);
                }
                plugins::RuleCarry::Generic => {
                    plugins::PluginRules::add_to_schedule(
                        app,
                        schedule,
                        system.pipe(
                            plugins::bevy_systems::carry_state_based::carry_state_based::<Out>,
                        ),
                        set,
                    );
                }
                plugins::RuleCarry::StateBased(cause)
                | plugins::RuleCarry::AtStepStart(cause, _)
                | plugins::RuleCarry::GameAndEvents(cause, _) => {
                    let carried =
                        system.pipe(move |In(out): In<Out>, mut actor: plugins::Actor| {
                            actor.carry_outcome(out.into_outcome(), rules::EventId(cause));
                        });
                    plugins::PluginRules::add_to_schedule(app, schedule, carried, set);
                }
            }
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::plugins::{Events, PluginRules};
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

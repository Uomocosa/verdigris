use bevy::ecs::system::IntoSystem;
use bevy::prelude::App;

use crate::StateBasedActions;
use crate::plugins;
use crate::plugins::traits::into_outcome::IntoOutcome;

pub fn add<S, Out, Marker>(rules: &mut plugins::PluginRules, system: S)
where
    S: IntoSystem<(), Out, Marker> + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    rules.changes.push(plugins::PluginChange::Add {
        apply: Box::new(move |app: &mut App| {
            app.add_systems(
                StateBasedActions,
                system.pipe(plugins::bevy_systems::carry_state_based::carry_state_based::<Out>),
            );
        }),
    });
}

#[cfg(test)]
mod tests {
    use crate::plugins::{Events, PluginRules};
    use magic_vocabulary::logic::Outcome;

    use super::add;

    #[test]
    fn test_usage() {
        fn house_rule(_events: Events) -> Outcome {
            Outcome::nothing()
        }
        let mut rules = PluginRules::default();
        add(&mut rules, house_rule);
        assert_eq!(rules.changes.len(), 1);
    }
}

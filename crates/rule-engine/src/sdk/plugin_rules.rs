use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::IntoSystem;
use derive_more::{Deref, DerefMut};

use crate::sdk;
use crate::sdk::traits::into_outcome::IntoOutcome;

#[derive(Default, Deref, DerefMut)]
pub struct PluginRules {
    pub changes: Vec<sdk::PluginChange>,
}

#[atomic_delegates]
impl PluginRules {
    pub fn replace<S, Out, Marker>(&mut self, id: &str, system: S)
    where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }

    pub fn add<S, Out, Marker>(&mut self, system: S)
    where
        S: IntoSystem<(), Out, Marker> + Send + 'static,
        Out: IntoOutcome + Send + Sync + 'static,
    {
    }
}

#[rustfmt::skip]
impl PluginRules {
    pub fn remove(&mut self, id: &str) { self.changes.push(sdk::PluginChange::Remove { id: id.to_owned() }); }
}

#[cfg(test)]
mod tests {
    use crate::sdk::{Events, Outcome, PluginRules};

    #[test]
    fn test_usage() {
        fn mill_into_exile(_events: Events) -> Outcome {
            Outcome::nothing()
        }
        fn no_changes(_rules: &mut PluginRules) {}
        let mut rules = PluginRules::default();
        rules.replace("701.17a", mill_into_exile);
        rules.add(mill_into_exile);
        rules.remove("704.5j");
        assert_eq!(rules.changes.len(), 3);
        no_changes(&mut PluginRules::default());
    }
}

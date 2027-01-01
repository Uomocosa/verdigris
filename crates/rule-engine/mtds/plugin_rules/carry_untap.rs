use bevy::ecs::system::IntoSystem;
use bevy::prelude::App;

use crate::events;
use crate::plugins;
use crate::plugins::traits::into_outcome::IntoOutcome;

pub fn carry_untap<S, Out, Marker>(
    app: &mut App,
    schedule: plugins::RuleSchedule,
    set: &'static str,
    system: S,
) where
    S: IntoSystem<(), Out, Marker> + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    plugins::PluginRules::add_after_untap(
        app,
        schedule,
        system.pipe(
            plugins::bevy_systems::carry_taps_untaps::carry_taps_untaps::<events::Untap, Out, _>(
                |untap: &events::Untap| untap.permanent,
                true,
            ),
        ),
        set,
    );
}

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::ScheduleCleanupPolicy::RemoveSystemsOnly;
    use bevy::prelude::{App, Update};
    use magic_vocabulary::logic::Outcome;

    use crate::Rule;
    use crate::events;
    use crate::plugins;
    use crate::rules::bevy_systems::trace_resolve::trace_resolve;

    use super::carry_untap;

    #[test]
    fn test_usage() {
        fn nothing() -> Outcome {
            Outcome::nothing()
        }
        let mut app = App::new();
        app.add_systems(Update, trace_resolve::<events::Untap>);
        carry_untap(&mut app, plugins::RuleSchedule::Update, "701.26b", nothing);
        assert!(matches!(
            app.remove_systems_in_set(Update, Rule("701.26b"), RemoveSystemsOnly),
            Ok(count) if count > 0
        ));
    }
}

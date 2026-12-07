use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::RuleSet;
use crate::rules_plugin::RulesPlugin;

pub fn resolution_pipeline(app: &mut App) {
    app.add_systems(
        Update,
        (
            RulesPlugin::resolution_setup_pipeline(),
            RulesPlugin::resolution_actions_pipeline(),
        )
            .chain()
            .in_set(RuleSet::Resolution),
    );
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Schedule, Update};

    use super::resolution_pipeline;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        resolution_pipeline(&mut app);
        assert_eq!(
            app.get_schedule(Update).map(Schedule::systems_len),
            Some(75),
            "400.6 performs in the settle chain; the deleted EnterTheBattlefield rules and their duplicate pipeline are gone"
        );
    }
}

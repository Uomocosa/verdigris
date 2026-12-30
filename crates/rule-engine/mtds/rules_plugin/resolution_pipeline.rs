use bevy::prelude::{App, IntoScheduleConfigs, Update};

use crate::Rule;
use crate::RuleSet;
use crate::rules_plugin::RulesPlugin;

pub fn resolution_pipeline(app: &mut App) {
    app.configure_sets(
        Update,
        (Rule("121.1"), Rule("701.17a"), Rule("119.3")).chain(),
    );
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
            Some(140),
            "400.6 and 122.6 perform in the settle chain; the 701.26a tap resolver (4 systems) is in the resolution actions set; the 701.3d detach system, the 701.12d exchange systems, the 701.21a sacrifice-trigger detector, the 608.2d untargeted-choice systems, the GainControl and ApplyModification replacement systems, the two 611.2a systems, the 701.23 search systems, the 701.24 shuffle systems, the 701.20a reveal systems (ripple's reveal-top and the named-card reveal, one chain registered once for both events), the 701.20e look-at-top (hideaway's look), the 401.4 put-on-bottom system and the 701.13a exile-from-top systems (cascade's exiling), the 702.88 rebound systems, the 707.10 copy-spell systems and the 729.2 merge systems are added systems, plus the one shared put-rest-after-cast system for 701.13a and 701.20a in place of their two separate after-cast systems; the 702.131a ascend spell system and the settle that performed its blessing are gone (the blessing is the keyword's spell ability before the spell's own instructions); + take_the_hybrid_color_answer in the r608_2 setup chain (107.4e: a held resolution payment asks which colour pays a hybrid symbol)"
        );
    }
}

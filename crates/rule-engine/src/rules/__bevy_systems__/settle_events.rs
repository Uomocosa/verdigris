use bevy::prelude::World;

use crate::EventsAnnounced;
use crate::SettleEvents;
use crate::effects;
use crate::rules;

pub fn settle_events(world: &mut World) {
    for pass in 0..rules::MAX_SETTLE_PASSES {
        if let Some(mut layer_changed) = world.get_resource_mut::<effects::LayerChanged>() {
            layer_changed.take();
        }
        let before = **world.resource::<EventsAnnounced>();
        world.run_schedule(SettleEvents);
        let after = **world.resource::<EventsAnnounced>();
        let layer_changed = world
            .get_resource_mut::<effects::LayerChanged>()
            .is_some_and(|mut layer_changed| layer_changed.take());
        bevy::log::trace!(
            target: "verdigris::117.5",
            pass,
            announced_before = before,
            announced_after = after,
            layer_changed,
            "settle pass"
        );
        if after == before && !layer_changed {
            return;
        }
    }
    bevy::log::error!(target: "verdigris::117.5", "settle did not converge");
}

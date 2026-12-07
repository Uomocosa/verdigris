use bevy::prelude::World;

use crate::EventsAnnounced;
use crate::SettleEvents;
use crate::rules;

pub fn settle_events(world: &mut World) {
    for pass in 0..rules::MAX_SETTLE_PASSES {
        let before = **world.resource::<EventsAnnounced>();
        world.run_schedule(SettleEvents);
        let after = **world.resource::<EventsAnnounced>();
        bevy::log::trace!(
            target: "verdigris::117.5",
            pass,
            announced_before = before,
            announced_after = after,
            "settle pass"
        );
        if after == before {
            return;
        }
    }
    bevy::log::error!(target: "verdigris::117.5", "settle did not converge");
}

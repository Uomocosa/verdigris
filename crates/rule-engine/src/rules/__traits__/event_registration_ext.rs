use bevy::prelude::App;
use bevy::prelude::IntoScheduleConfigs;
use bevy::prelude::Update;

use crate::Attempt;
use crate::Did;
use crate::May;
use crate::Resolve;
use crate::RuleSet;
use crate::SettleEvents;
use crate::history;
use crate::rules;
use magic_vocabulary::logic::event::Event;

pub trait EventRegistrationExt {
    fn register(app: &mut App);
}

impl<E: Event> EventRegistrationExt for E {
    fn register(app: &mut App) {
        app.add_message::<Attempt<E>>()
            .add_message::<rules::ReplacedAttempt<E>>()
            .add_message::<Resolve<E>>()
            .add_message::<May<E>>()
            .add_message::<Did<E>>();
        app.add_systems(
            Update,
            history::bevy_systems::record_did::record_did::<E>.in_set(RuleSet::Cleanup),
        );
        app.add_systems(
            SettleEvents,
            rules::bevy_systems::count_announced_events::count_announced_events::<E>
                .in_set(RuleSet::SettleCounting),
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Messages};

    use crate::events::Draw;
    use crate::rules::traits::event_registration_ext::EventRegistrationExt;
    use crate::{Attempt, Did, May, Resolve};
    use magic_vocabulary::logic::event::Event;
    use magic_vocabulary::terms::EventId;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        Draw::register(&mut app);
        assert_eq!(Draw::ID, EventId("121.1/draw"));
        assert!(app.world().get_resource::<Messages<Attempt<Draw>>>().is_some());
        assert!(app.world().get_resource::<Messages<Resolve<Draw>>>().is_some());
        assert!(app.world().get_resource::<Messages<May<Draw>>>().is_some());
        assert!(app.world().get_resource::<Messages<Did<Draw>>>().is_some());
    }
}

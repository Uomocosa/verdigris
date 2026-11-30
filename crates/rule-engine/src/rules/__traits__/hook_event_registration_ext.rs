use bevy::prelude::App;

use crate::{HooksDone, rules::traits::event_registration_ext::EventRegistrationExt};
use crate::{actions, rules};
use vocabulary::rules::traits::hook_event::HookEvent;

pub trait HookEventRegistrationExt {
    fn register(app: &mut App);
}

impl<E: HookEvent> HookEventRegistrationExt for E {
    fn register(app: &mut App) {
        app.add_message::<HooksDone<E>>();
        <rules::Hooked<E> as EventRegistrationExt>::register(app);
        app.init_resource::<rules::HookQueue<E>>()
            .insert_resource(actions::PendingMayAsks::<rules::Hooked<E>>(Vec::new()))
            .insert_resource(actions::AcceptedMays::<rules::Hooked<E>>(Vec::new()));
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::actions;
    use crate::events;
    use crate::rules;
    use crate::rules::traits::hook_event_registration_ext::HookEventRegistrationExt;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        events::OpeningHandAction::register(&mut app);
        assert!(
            app.world().get_resource::<rules::HookQueue<events::OpeningHandAction>>().is_some()
        );
        assert!(
            app.world()
                .get_resource::<actions::PendingMayAsks<rules::Hooked<events::OpeningHandAction>>>()
                .is_some()
        );
    }
}

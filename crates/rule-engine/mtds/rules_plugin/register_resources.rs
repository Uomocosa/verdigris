use bevy::prelude::App;

use crate::AnswerStore;
use crate::EventsAnnounced;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::datalog;
use crate::effects;
use crate::history;
use crate::rules;
use crate::stack;
use crate::turns;

pub fn register_resources(app: &mut App) {
    app.init_resource::<actions::PendingChoice>();
    app.init_resource::<rules::GameRng>();
    app.world_mut().spawn(datalog::Ruleset::default());
    app.init_resource::<datalog::TranslationFailures>();
    app.init_resource::<actions::LegalActions>();
    app.init_resource::<actions::AskQueue>();
    app.init_resource::<turns::BandBlocksToAnnounce>();
    app.init_resource::<turns::CombatDamageParticipants>();
    app.init_resource::<turns::PendingAttackCosts>();
    app.init_resource::<turns::DayNight>();
    app.world_mut().spawn(history::GameHistory::default());
    app.init_resource::<StateBasedActionsPerformed>();
    app.world_mut().spawn(AnswerStore::default());
    app.init_resource::<EventsAnnounced>();
    app.init_resource::<effects::LayerChanged>();
    app.init_resource::<effects::Timestamp>();
    app.init_resource::<stack::TriggerQueue>();
    app.init_resource::<stack::PendingFreeCasts>();
    app.init_resource::<stack::PendingTopCards>();
    app.init_resource::<stack::ResolutionMayState>();
    app.init_resource::<stack::ResolutionPayment>();
}

#[cfg(test)]
mod tests {
    use bevy::prelude::App;

    use crate::actions;
    use crate::stack;
    use crate::turns;

    use super::register_resources;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        register_resources(&mut app);
        assert!(app.world().get_resource::<actions::PendingChoice>().is_some());
        assert!(app.world().get_resource::<stack::PendingFreeCasts>().is_some());
        assert!(app.world().get_resource::<turns::PendingAttackCosts>().is_some());
    }
}

use bevy::prelude::App;

use crate::EventsAnnounced;
use crate::StateBasedActionsPerformed;
use crate::actions;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::history;
use crate::rules;
use crate::rules::traits::event_registration_ext::EventRegistrationExt;
use crate::rules::traits::hook_event_registration_ext::HookEventRegistrationExt;
use crate::stack;
use crate::turns;

pub fn register_messages_and_resources(app: &mut App) {
    app.add_message::<actions::PlayerAction>()
        .add_message::<actions::Rejected>()
        .add_message::<actions::Ask>()
        .add_message::<actions::Answered>()
        .add_message::<stack::Resolution>();
    events::Activate::register(app);
    events::AddPhase::register(app);
    events::AddTurn::register(app);
    events::Attach::register(app);
    events::Detach::register(app);
    events::Exchange::register(app);
    app.add_message::<events::ExchangeRequest>();
    events::BecomeTarget::register(app);
    events::LoseGame::register(app);
    events::LoseUnspentMana::register(app);
    events::WinGame::register(app);
    events::DrawFromEmptyLibrary::register(app);
    events::Draw::register(app);
    events::LoseLife::register(app);
    events::Discard::register(app);
    app.add_message::<actions::DiscardRequest>();
    events::Regenerate::register(app);
    events::RegenerationApplied::register(app);
    events::RemoveDamage::register(app);
    events::Sacrifice::register(app);
    app.add_message::<events::sacrifice::SacrificeRequest>();
    app.add_message::<events::ChooseRequest>();
    events::CopySpell::register(app);
    app.add_message::<events::OpponentCopyRequest>();
    events::Search::register(app);
    events::Cascade::register(app);
    events::CastDuringResolution::register(app);
    events::Ripple::register(app);
    events::Shuffle::register(app);
    events::GainLife::register(app);
    events::PutCounters::register(app);
    events::ModifyPowerToughness::register(app);
    events::GainKeyword::register(app);
    events::ApplyModification::register(app);
    events::GainControl::register(app);
    events::BecomeColor::register(app);
    events::BecomeDesignation::register(app);
    events::BecomesDay::register(app);
    events::BecomesNight::register(app);
    events::LinkObjects::register(app);
    events::Pair::register(app);
    events::IncreaseSpeed::register(app);
    events::SetLifeTotal::register(app);
    events::RemoveCounters::register(app);
    events::Mill::register(app);
    events::Create::register(app);
    events::Destroy::register(app);
    events::Counter::register(app);
    events::DealDamage::register(app);
    events::MoveToZone::register(app);
    events::BeginTheGameOnTheBattlefield::register(app);
    events::OpeningHandAction::register(app);
    events::Untap::register(app);
    events::Attack::register(app);
    events::Cast::register(app);
    events::DeclareAttackers::register(app);
    events::DeclareBlocker::register(app);
    events::DeclareBlockers::register(app);
    events::BecomeBlocking::register(app);
    events::BecomeBlocked::register(app);
    events::BecomeUnblocked::register(app);
    events::Tap::register(app);
    events::PhaseOut::register(app);
    events::PhaseIn::register(app);
    events::TurnFaceDown::register(app);
    events::Transform::register(app);
    events::Convert::register(app);
    events::TurnFaceUp::register(app);
    events::Play::register(app);
    events::Plot::register(app);
    events::Foretell::register(app);
    app.add_message::<turns::StepStarted>()
        .add_message::<turns::NextStep>()
        .add_message::<turns::AllPlayersPassed>()
        .add_message::<turns::MulligansComplete>()
        .add_message::<turns::TurnStarted>();
    app.init_resource::<actions::PendingChoice>();
    app.init_resource::<rules::GameRng>();
    app.world_mut().spawn(datalog::Ruleset::default());
    app.init_resource::<datalog::TranslationFailures>();
    app.init_resource::<actions::LegalActions>();
    app.init_resource::<actions::AskQueue>();
    app.init_resource::<turns::BandBlocksToAnnounce>();
    app.init_resource::<turns::CombatDamageParticipants>();
    app.init_resource::<turns::DayNight>();
    app.world_mut().spawn(history::GameHistory::default());
    app.init_resource::<StateBasedActionsPerformed>();
    app.init_resource::<EventsAnnounced>();
    app.init_resource::<effects::LayerChanged>();
    app.init_resource::<effects::Timestamp>();
    app.init_resource::<stack::TriggerQueue>();
    app.init_resource::<stack::PendingFreeCasts>();
    app.init_resource::<stack::ResolutionMayState>();
    app.init_resource::<stack::ResolutionPayment>();
}

#[cfg(test)]
mod tests {
    use bevy::prelude::{App, Messages};

    use crate::actions;
    use crate::datalog;
    use crate::stack;
    use crate::turns;

    use super::register_messages_and_resources;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        register_messages_and_resources(&mut app);
        assert!(app.world().get_resource::<Messages<actions::PlayerAction>>().is_some());
        assert!(app.world().get_resource::<Messages<turns::StepStarted>>().is_some());
        assert!(app.world().get_resource::<actions::PendingChoice>().is_some());
        let mut singletons = app.world_mut().query::<&datalog::Ruleset>();
        assert_eq!(singletons.iter(app.world()).count(), 1);
        assert!(app.world().get_resource::<datalog::TranslationFailures>().is_some());
        assert!(app.world().get_resource::<stack::ResolutionMayState>().is_some());
        assert!(app.world().get_resource::<stack::ResolutionPayment>().is_some());
    }
}

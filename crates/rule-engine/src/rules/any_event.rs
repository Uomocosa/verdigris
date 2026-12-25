use crate::events;
use bevy::prelude::Commands;

use crate::Attempt;
use crate::actions;
use crate::rules;
use vocabulary::logic::event::Event;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnyEvent {
    WinGame(events::WinGame),
    LoseGame(events::LoseGame),
    Attach(events::Attach),
    Detach(events::Detach),
    Exchange(events::Exchange),
    RequestExchange(events::ExchangeRequest),
    AddPhase(events::AddPhase),
    AddTurn(events::AddTurn),
    DrawFromEmptyLibrary(events::DrawFromEmptyLibrary),
    Draw(events::Draw),
    LoseLife(events::LoseLife),
    Discard(events::Discard),
    RequestDiscard(actions::DiscardRequest),
    GainLife(events::GainLife),
    MoveToZone(events::MoveToZone),
    PutCounters(events::PutCounters),
    RemoveCounters(events::RemoveCounters),
    ModifyPowerToughness(events::ModifyPowerToughness),
    GainKeyword(events::GainKeyword),
    ApplyModification(events::ApplyModification),
    GainControl(events::GainControl),
    Untap(events::Untap),
    Tap(events::Tap),
    PhaseOut(events::PhaseOut),
    PhaseIn(events::PhaseIn),
    TurnFaceDown(events::TurnFaceDown),
    Transform(events::Transform),
    Convert(events::Convert),
    BecomeDesignation(events::BecomeDesignation),
    Devour(events::Devour),
    LinkObjects(events::LinkObjects),
    Pair(events::Pair),
    BecomeColor(events::BecomeColor),
    SetLifeTotal(events::SetLifeTotal),
    Mill(events::Mill),
    Create(events::Create),
    Destroy(events::Destroy),
    Regenerate(events::Regenerate),
    RegenerationApplied(events::RegenerationApplied),
    RemoveDamage(events::RemoveDamage),
    Sacrifice(events::Sacrifice),
    RequestSacrifice(events::sacrifice::SacrificeRequest),
    RequestChoose(events::ChooseRequest),
    Search(events::Search),
    Shuffle(events::Shuffle),
    Counter(events::Counter),
    DealDamage(events::DealDamage),
    BeginTheGameOnTheBattlefield(events::BeginTheGameOnTheBattlefield),
    CopySpell(events::CopySpell),
    OpponentCopyRequest(events::OpponentCopyRequest),
    OpenAttraction(events::OpenAttraction),
    ExileFromTop(events::ExileFromTop),
    CastDuringResolution(events::CastDuringResolution),
    RevealTop(events::RevealTop),
    LookAtTop(events::LookAtTop),
    PutOnBottom(events::PutOnBottom),
    IncreaseSpeed(events::IncreaseSpeed),
}

#[rustfmt::skip]
impl AnyEvent {
    pub fn announce(self, commands: &mut Commands) { self.announce_with_applied(commands, &[]); }
    pub fn announce_attempt<E: Event>(commands: &mut Commands, happened: E) { commands.write_message(Attempt(happened)); }
}

impl AnyEvent {
    pub fn announce_with_applied(
        self,
        commands: &mut Commands,
        applied: &[rules::ReplacementInstance],
    ) {
        match self {
            Self::WinGame(happened) => Self::announce_attempt(commands, happened),
            Self::LoseGame(happened) => Self::announce_attempt(commands, happened),
            Self::Attach(happened) => Self::announce_attempt(commands, happened),
            Self::Detach(happened) => Self::announce_attempt(commands, happened),
            Self::Exchange(happened) => Self::announce_attempt(commands, happened),
            Self::RequestExchange(requested) => {
                commands.write_message(requested);
            }
            Self::AddPhase(happened) => Self::announce_attempt(commands, happened),
            Self::AddTurn(happened) => Self::announce_attempt(commands, happened),
            Self::DrawFromEmptyLibrary(happened) => Self::announce_attempt(commands, happened),
            Self::Draw(happened) => Self::announce_event(commands, &happened, applied),
            Self::LoseLife(happened) => Self::announce_event(commands, &happened, applied),
            Self::Discard(happened) => Self::announce_attempt(commands, happened),
            Self::RequestDiscard(requested) => {
                commands.write_message(requested);
            }
            Self::GainLife(happened) => Self::announce_event(commands, &happened, applied),
            Self::MoveToZone(happened) => Self::announce_event(commands, &happened, applied),
            Self::PutCounters(happened) => Self::announce_attempt(commands, happened),
            Self::RemoveCounters(happened) => Self::announce_attempt(commands, happened),
            Self::ModifyPowerToughness(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::GainKeyword(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::ApplyModification(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::GainControl(happened) => Self::announce_attempt(commands, happened),
            Self::Untap(happened) => Self::announce_attempt(commands, happened),
            Self::Tap(happened) => Self::announce_attempt(commands, happened),
            Self::PhaseOut(happened) => Self::announce_attempt(commands, happened),
            Self::PhaseIn(happened) => Self::announce_attempt(commands, happened),
            Self::TurnFaceDown(happened) => Self::announce_attempt(commands, happened),
            Self::Transform(happened) => Self::announce_attempt(commands, happened),
            Self::Convert(happened) => Self::announce_attempt(commands, happened),
            Self::BecomeDesignation(happened) => Self::announce_attempt(commands, happened),
            Self::Devour(happened) => Self::announce_attempt(commands, happened),
            Self::LinkObjects(happened) => Self::announce_attempt(commands, happened),
            Self::Pair(happened) => Self::announce_attempt(commands, happened),
            Self::BecomeColor(happened) => Self::announce_attempt(commands, happened),
            Self::SetLifeTotal(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::Mill(happened) => Self::announce_event(commands, &happened, applied),

            Self::Create(happened) => Self::announce_event(commands, &happened, applied),
            Self::Destroy(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::Regenerate(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::RegenerationApplied(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::RemoveDamage(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::Sacrifice(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::RequestSacrifice(requested) => {
                commands.write_message(requested);
            }
            Self::RequestChoose(requested) => {
                commands.write_message(requested);
            }
            Self::Search(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::Shuffle(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::Counter(happened) => Self::announce_event(commands, &happened, applied),
            Self::DealDamage(happened) => Self::announce_event(commands, &happened, applied),
            Self::BeginTheGameOnTheBattlefield(happened) => {
                commands.write_message(Attempt(happened));
            }
            Self::CopySpell(happened) => Self::announce_event(commands, &happened, applied),
            Self::OpponentCopyRequest(request) => {
                commands.write_message(request);
            }
            Self::OpenAttraction(happened) => Self::announce_attempt(commands, happened),
            Self::ExileFromTop(happened) => Self::announce_attempt(commands, happened),
            Self::CastDuringResolution(happened) => {
                Self::announce_event(commands, &happened, applied);
            }
            Self::RevealTop(happened) => Self::announce_attempt(commands, happened),
            Self::LookAtTop(happened) => Self::announce_attempt(commands, happened),
            Self::PutOnBottom(happened) => Self::announce_attempt(commands, happened),
            Self::IncreaseSpeed(happened) => Self::announce_attempt(commands, happened),
        }
    }
}

impl AnyEvent {
    pub(crate) fn announce_event<E: Event>(
        commands: &mut Commands,
        event: &E,
        applied: &[rules::ReplacementInstance],
    ) {
        if applied.is_empty() {
            commands.write_message(Attempt(event.clone()));
        } else {
            commands.write_message(rules::ReplacedAttempt {
                event: event.clone(),
                applied: applied.to_vec(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::{Commands, MessageReader};

    use crate::Attempt;
    use crate::rules;
    use crate::testing::*;

    use super::AnyEvent;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                AnyEvent::WinGame(events::WinGame { player }).announce(&mut commands);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(move |mut reader: MessageReader<Attempt<events::WinGame>>| {
                assert!(reader.read().any(|attempt| **attempt == events::WinGame { player }));
            })
            .unwrap();
    }

    #[test]
    fn remove_damage_is_announced_as_an_attempt() {
        let (mut game, _) = MockGame::new([P1, P2]);
        let event = events::RemoveDamage {
            permanent: bevy::prelude::Entity::PLACEHOLDER,
            cause: rules::EventId("120.6/remove-damage"),
        };
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                AnyEvent::RemoveDamage(event).announce(&mut commands);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut reader: MessageReader<Attempt<events::RemoveDamage>>| {
                    let attempts: Vec<_> = reader.read().collect();
                    assert_eq!(attempts.len(), 1);
                    assert_eq!(**attempts[0], event);
                },
            )
            .unwrap();
    }

    #[test]
    fn announce_with_applied_carries_the_applied_changes() {
        let (mut game, [p1, _]) = MockGame::new([P1, P2]);
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 2,
            cause: rules::EventId("121.1/draw"),
        };
        let applied = vec![rules::ReplacementInstance {
            source: bevy::prelude::Entity::PLACEHOLDER,
            change: rules::RuleChange {
                target: rules::Target::event::<events::Draw>(),
                change: rules::Change::Must,
            },
            pair: None,
        }];
        let applied_for_announce = applied.clone();
        game.app
            .world_mut()
            .run_system_once(move |mut commands: Commands| {
                AnyEvent::Draw(event.clone())
                    .announce_with_applied(&mut commands, &applied_for_announce);
            })
            .unwrap();
        game.app
            .world_mut()
            .run_system_once(
                move |mut reader: MessageReader<rules::ReplacedAttempt<events::Draw>>| {
                    let attempts: Vec<_> = reader.read().collect();
                    assert_eq!(attempts.len(), 1);
                    assert!(attempts.iter().all(|attempt| {
                        attempt.event.amount == 2
                            && attempt.event.player == player
                            && attempt.applied == applied
                    }));
                },
            )
            .unwrap();
    }
}

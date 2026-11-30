use bevy::prelude::Entity;

use crate::{actions, events, players, rules};
use vocabulary::rules::traits::event::Event;

pub trait EventTemplateInstantiateExt {
    fn instantiate<E: Event>(&self, event: &E, answers: &rules::Rules) -> rules::AnyEvent;
}

impl EventTemplateInstantiateExt for rules::EventTemplate {
    fn instantiate<E: Event>(&self, event: &E, answers: &rules::Rules) -> rules::AnyEvent {
        let fallback = E::args()
            .iter()
            .find_map(|id| match event.arg(*id) {
                Some(rules::ArgValue::Player(player)) => Some(player),
                _ => None,
            })
            .unwrap_or(players::PlayerId(Entity::PLACEHOLDER));
        let holder = |who: &rules::ArgRef| match answers.resolve(*who, event) {
            Some(rules::ArgValue::Player(player)) => player,
            Some(rules::ArgValue::Entity(entity)) => players::PlayerId(entity),
            _ => fallback,
        };
        let object = |what: &rules::ArgRef| match answers.resolve(*what, event) {
            Some(rules::ArgValue::Entity(entity)) => entity,
            Some(rules::ArgValue::Player(player)) => *player,
            Some(rules::ArgValue::Entities(entities)) => {
                entities.first().copied().unwrap_or(*fallback)
            }
            _ => *fallback,
        };
        let amount = |amount: &rules::Amount| match amount {
            rules::Amount::Fixed(fixed) => *fixed,
            rules::Amount::FromArg(id) => match event.arg(*id) {
                Some(rules::ArgValue::Amount(found)) => found,
                _ => 0,
            },
        };
        match self {
            Self::WinGame { who } => rules::AnyEvent::WinGame(events::WinGame {
                player: holder(who),
            }),
            Self::LoseGame { who } => rules::AnyEvent::LoseGame(events::LoseGame {
                player: holder(who),
            }),
            Self::Draw {
                who,
                amount: template_amount,
            } => rules::AnyEvent::Draw(events::Draw {
                player: holder(who),
                amount: amount(template_amount),
                cause: E::ID,
            }),
            Self::LoseLife {
                who,
                amount: template_amount,
            } => rules::AnyEvent::LoseLife(events::LoseLife {
                player: holder(who),
                amount: amount(template_amount),
            }),
            Self::Discard {
                who,
                amount: template_amount,
            } => rules::AnyEvent::RequestDiscard(actions::DiscardRequest {
                player: holder(who),
                count: amount(template_amount),
                cause: E::ID,
            }),
            Self::GainLife {
                who,
                amount: template_amount,
            } => rules::AnyEvent::GainLife(events::GainLife {
                player: holder(who),
                amount: amount(template_amount),
            }),
            Self::Mill {
                who,
                amount: template_amount,
            } => rules::AnyEvent::Mill(events::Mill {
                player: holder(who),
                amount: amount(template_amount),
                cause: E::ID,
            }),
            Self::PutCounters {
                who,
                kind,
                amount: template_amount,
            } => rules::AnyEvent::PutCounters(events::PutCounters {
                recipient: object(who),
                kind: *kind,
                amount: amount(template_amount),
            }),
            Self::BeginTheGameOnTheBattlefield => rules::AnyEvent::BeginTheGameOnTheBattlefield(
                events::BeginTheGameOnTheBattlefield {
                    card: E::args()
                        .iter()
                        .find_map(|id| match event.arg(*id) {
                            Some(rules::ArgValue::Entity(entity)) => Some(entity),
                            _ => None,
                        })
                        .unwrap_or(Entity::PLACEHOLDER),
                },
            ),
            Self::Exile { what } => rules::AnyEvent::Exile(events::Exile {
                object: object(what),
                cause: E::ID,
            }),
            #[rustfmt::skip]
            Self::RegenerationApplied { what } => rules::AnyEvent::RegenerationApplied(events::RegenerationApplied { permanent: object(what), cause: E::ID }),
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::Entity;

    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::rules::traits::event_template_instantiate_ext::EventTemplateInstantiateExt;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use vocabulary::rules::traits::event::Event;

    #[test]
    fn test_usage() {
        let player = Entity::PLACEHOLDER;
        let happened = events::DrawFromEmptyLibrary {
            player: players::PlayerId(player),
        };
        let template = rules::EventTemplate::WinGame {
            who: events::DrawFromEmptyLibrary::PLAYER.into(),
        };
        let (mut game, _) = MockGame::new([P1, P2]);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    template.instantiate(&happened, &answers),
                    rules::AnyEvent::WinGame(events::WinGame {
                        player: players::PlayerId(player)
                    })
                );
                assert_eq!(
                    rules::EventTemplate::LoseGame {
                        who: events::DrawFromEmptyLibrary::PLAYER.into(),
                    }
                    .instantiate(&happened, &answers),
                    rules::AnyEvent::LoseGame(events::LoseGame {
                        player: players::PlayerId(player)
                    })
                );
                assert_eq!(
                    rules::EventTemplate::Exile {
                        what: events::DrawFromEmptyLibrary::PLAYER.into(),
                    }
                    .instantiate(&happened, &answers),
                    rules::AnyEvent::Exile(events::Exile {
                        object: player,
                        cause: events::DrawFromEmptyLibrary::ID,
                    })
                );
                assert_eq!(
                    rules::EventTemplate::RegenerationApplied {
                        what: events::DrawFromEmptyLibrary::PLAYER.into(),
                    }
                    .instantiate(&happened, &answers),
                    rules::AnyEvent::RegenerationApplied(events::RegenerationApplied {
                        permanent: player,
                        cause: events::DrawFromEmptyLibrary::ID,
                    })
                );
            })
            .unwrap();
    }
}

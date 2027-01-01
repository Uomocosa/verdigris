use magic_vocabulary::logic::Outcome;
use magic_vocabulary::logic::event::Event;

use crate::Call;
use crate::Reply;
use crate::basic::newtypes::PerEvent;
use crate::basic::structs::{AllEvents, GameAndEvent, GameAndEvents, Listed, WholeGame};
use crate::basic::type_aliases::RuleList;
use crate::events::Events;
use crate::traits::heard::Heard;
use crate::traits::into_reply::IntoReply;

pub trait WasmRule<G, Kind> {
    fn answer(self, call: Call<G>) -> Reply;
}

impl<G, E, F> WasmRule<G, PerEvent<E>> for F
where
    E: Heard + Event,
    F: Fn(E) -> Outcome,
{
    fn answer(self, call: Call<G>) -> Reply {
        call.events.iter().filter_map(E::heard).map(self).collect::<Outcome>().into_reply()
    }
}

impl<G, R, F> WasmRule<G, (WholeGame, R)> for F
where
    R: IntoReply,
    F: Fn(&G) -> R,
{
    fn answer(self, call: Call<G>) -> Reply {
        self(&call.game).into_reply()
    }
}

impl<G, R, F> WasmRule<G, (AllEvents, R)> for F
where
    R: IntoReply,
    F: Fn(&Events) -> R,
{
    fn answer(self, call: Call<G>) -> Reply {
        self(&Events {
            events: call.events,
        })
        .into_reply()
    }
}

impl<G, R, F> WasmRule<G, (GameAndEvents, R)> for F
where
    R: IntoReply,
    F: Fn(&G, &Events) -> R,
{
    fn answer(self, call: Call<G>) -> Reply {
        let events = Events {
            events: call.events,
        };
        self(&call.game, &events).into_reply()
    }
}

impl<G, F> WasmRule<G, Listed> for F
where
    F: Fn() -> RuleList,
{
    fn answer(self, call: Call<G>) -> Reply {
        let events = Events {
            events: call.events,
        };
        self().iter().map(|rule| rule.answer(&events)).collect::<Outcome>().into_reply()
    }
}

impl<G, E, F> WasmRule<G, (GameAndEvent, PerEvent<E>)> for F
where
    E: Heard + Event,
    F: Fn(&G, E) -> Outcome,
{
    fn answer(self, call: Call<G>) -> Reply {
        let heard = call.events.iter().filter_map(E::heard);
        heard.map(|event| self(&call.game, event)).collect::<Outcome>().into_reply()
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use magic_vocabulary::events::LoseLife;
    use magic_vocabulary::logic::{EventById, Outcome};
    use magic_vocabulary::terms;

    use crate::Call;
    use crate::Waiting;
    use crate::basic::structs::PendingQuestion;
    use crate::events::Events;

    use super::WasmRule;

    #[test]
    fn test_usage() {
        fn per_loss(loss: LoseLife) -> Outcome {
            let LoseLife {
                player,
                amount,
                then,
                ..
            } = loss;
            drop(then);
            player.life().decrease(amount)
        }

        fn whole_game(_game: &[u32; 3]) -> Result<Outcome, Waiting> {
            Err(Waiting {
                questions: vec![PendingQuestion {
                    id: terms::ChoiceId("test/choice"),
                    player: terms::PlayerId(Entity::from_bits(2)),
                    count: 1,
                    among: vec![Entity::from_bits(10)],
                }],
            })
        }

        fn from_events(events: &Events) -> Outcome {
            events
                .resolve::<LoseLife>()
                .into_iter()
                .map(|loss| loss.player.life().decrease(loss.amount))
                .collect()
        }

        fn from_game_and_events(game: &[u32; 3], events: &Events) -> Outcome {
            if game[0] == 7 {
                from_events(events)
            } else {
                Outcome::nothing()
            }
        }

        let player = terms::PlayerId(Entity::from_bits(1));
        let call = Call {
            events: vec![
                EventById::lose_life(player, 3),
                EventById::lose_life(player, 2),
            ],
            game: [7_u32, 8, 9],
        };
        let reply = WasmRule::answer(per_loss, call.clone());
        assert_eq!(reply.outcome.actions.len(), 2);
        assert_eq!(reply.questions.len(), 0);
        let reply = WasmRule::answer(whole_game, call.clone());
        assert_eq!(reply.questions.len(), 1);
        assert!(reply.outcome.is_empty());
        let reply = WasmRule::answer(from_events, call.clone());
        assert_eq!(reply.outcome.actions.len(), 2);
        let reply = WasmRule::answer(from_game_and_events, call);
        assert_eq!(reply.outcome.actions.len(), 2);
    }
}

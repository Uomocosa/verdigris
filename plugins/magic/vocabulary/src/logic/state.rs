use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;

use crate::logic;
use crate::terms;

/// A state a rule can give or take from an object or player (701.26b: an untapped
/// permanent `becomes(!TAPPED)`; 507.1: the chosen player `becomes(DEFENDING_PLAYER_STATE)`).
///
/// A state names one component and whether it is held, so `becomes` takes a state and
/// never a filter: `becomes(creature() | red())` does not compile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    pub component: terms::ComponentId,
    pub held: bool,
}

impl State {
    /// This component, held.
    #[must_use]
    pub const fn of<C: logic::ComponentIdentity>() -> Self {
        Self {
            component: C::ID,
            held: true,
        }
    }
}

#[atomic_delegates]
impl std::ops::Not for State {
    type Output = Self;
    fn not(self) -> Self {}
}

impl logic::Becomes<State> for Entity {
    type Output = logic::Outcome;

    fn becomes(self, state: State) -> logic::Outcome {
        logic::Outcome {
            actions: vec![logic::Action::becomes(self, state.component, state.held)],
        }
    }
}

impl logic::Becomes<State> for terms::PlayerId {
    type Output = logic::Outcome;

    fn becomes(self, state: State) -> logic::Outcome {
        logic::Outcome {
            actions: vec![logic::Action::becomes(*self, state.component, state.held)],
        }
    }
}

impl<T> logic::Becomes<State> for Option<T>
where
    T: logic::Becomes<State, Output = logic::Outcome>,
{
    type Output = logic::Outcome;

    fn becomes(self, state: State) -> logic::Outcome {
        self.map_or_else(logic::Outcome::nothing, |subject| subject.becomes(state))
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::logic::{Action, Becomes, Outcome, State};
    use crate::terms;

    #[test]
    fn test_usage() {
        let permanent = Entity::from_bits(3);
        let untapped = permanent.becomes(!State::of::<terms::Tapped>());
        assert_eq!(
            untapped.actions,
            vec![Action::Becomes {
                subject: permanent,
                state: terms::ComponentId("tapped"),
                held: false,
            }]
        );
        let player = terms::PlayerId(Entity::from_bits(1));
        let defending = Some(player).becomes(State::of::<terms::DefendingPlayer>());
        assert_eq!(defending.actions.len(), 1);
        let nobody: Option<terms::PlayerId> = None;
        assert_eq!(
            nobody.becomes(State::of::<terms::DefendingPlayer>()).actions.len(),
            0
        );
        assert_eq!(Outcome::nothing().actions.len(), 0);
    }
}

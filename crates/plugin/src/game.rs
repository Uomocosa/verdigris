use atomic_delegate_macros::atomic_delegates;

use crate::Waiting;
use crate::basic::structs::{GuestAnswer, Permanent, PlayerSnapshot};
use crate::player::Player;
use magic_vocabulary::logic::{All, Filter, Outcome, Question, Step};
use magic_vocabulary::terms;

#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Game {
    pub players: Vec<PlayerSnapshot>,
    pub active_player: Option<u32>,
    pub priority_holder: Option<u32>,
    pub step: Option<Step>,
    pub permanents: Vec<Permanent>,
    pub answers: Vec<GuestAnswer>,
}

#[rustfmt::skip]
impl Game {
    #[must_use] pub fn active_player(&self) -> Option<Player> { self.active_player.and_then(|handle| self.player_of(handle)) }

    #[must_use] pub fn priority_holder(&self) -> Option<Player> { self.priority_holder.and_then(|handle| self.player_of(handle)) }

}

#[atomic_delegates]
impl Game {
    #[must_use]
    pub fn player_of(&self, handle: u32) -> Option<Player> {}

    #[must_use]
    pub fn players_in_apnap_order(&self) -> Vec<terms::PlayerId> {}

    #[must_use]
    pub fn opponents_of(&self, player: terms::PlayerId) -> Vec<terms::PlayerId> {}

    pub fn each_player<F>(&self, each: F) -> Outcome
    where
        F: Fn(Player) -> Outcome,
    {
    }

    #[must_use]
    pub fn all(&self, filter: Filter) -> All {}

    pub fn ask(&self, question: &Question) -> Result<Vec<terms::Card>, Waiting> {}

    pub fn ask_one_of(
        &self,
        player: terms::PlayerId,
        among: &[terms::PlayerId],
    ) -> Result<terms::PlayerId, Waiting> {
    }
}

impl Game {
    #[must_use]
    pub(crate) fn holds(
        permanent: &Permanent,
        condition: &magic_vocabulary::logic::Condition,
    ) -> bool {
        use magic_vocabulary::logic::{ComponentRef, Condition};
        use magic_vocabulary::terms::{CardType, Characteristic};
        match condition {
            Condition::True => true,
            Condition::All(children) => children.iter().all(|child| Self::holds(permanent, child)),
            Condition::Any(children) => children.iter().any(|child| Self::holds(permanent, child)),
            Condition::Not(child) => !Self::holds(permanent, child),
            Condition::Has(component)
                if *component == ComponentRef::of::<terms::OnBattlefield>() =>
            {
                true
            }
            Condition::CardType(card_type) => {
                permanent.face_down && *card_type == CardType::Creature
                    || permanent.types.contains(card_type)
            }
            Condition::Supertype(supertype) => {
                !permanent.face_down && permanent.supertypes.contains(supertype)
            }
            Condition::Subtype(subtype) => {
                !permanent.face_down && permanent.subtypes.contains(subtype)
            }
            Condition::Color(color) => permanent.colors.contains(color),
            Condition::HasKeyword(keyword) => {
                !permanent.face_down && permanent.keywords.contains(keyword)
            }
            Condition::Characteristic(Characteristic::Toughness, comparison) => {
                permanent.toughness.is_some_and(|value| Self::compared(value, comparison))
            }
            Condition::Characteristic(Characteristic::Power, comparison) => {
                permanent.power.is_some_and(|value| Self::compared(value, comparison))
            }
            _ => false,
        }
    }

    #[must_use]
    pub(crate) const fn compared(
        value: i32,
        comparison: &magic_vocabulary::logic::Comparison,
    ) -> bool {
        match comparison {
            magic_vocabulary::logic::Comparison::OrMore(threshold) => value >= *threshold,
            magic_vocabulary::logic::Comparison::OrLess(threshold) => value <= *threshold,
            magic_vocabulary::logic::Comparison::Exactly(threshold) => value == *threshold,
            magic_vocabulary::logic::Comparison::GreaterThan(threshold) => value > *threshold,
            magic_vocabulary::logic::Comparison::LessThan(threshold) => value < *threshold,
            magic_vocabulary::logic::Comparison::Characteristic(_, _)
            | magic_vocabulary::logic::Comparison::PlayerQuantity(_, _) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::basic::structs::PlayerSnapshot;
    use crate::game::Game;

    #[test]
    fn test_usage() {
        let game = Game {
            players: vec![
                PlayerSnapshot {
                    handle: 1,
                    life: 20,
                },
                PlayerSnapshot { handle: 2, life: 7 },
            ],
            active_player: Some(2),
            priority_holder: Some(1),
            ..Game::default()
        };
        let active = game.active_player().unwrap();
        assert_eq!(*active.id, Entity::from_bits(2));
        assert_eq!(active.life(), 7);
        let holder = game.priority_holder().unwrap();
        assert_eq!(*holder.id, Entity::from_bits(1));
        assert_eq!(Game::default().active_player(), None);
    }
}

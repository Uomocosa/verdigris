use atomic_delegate_macros::atomic_delegates;
use bevy::ecs::system::SystemParam;
use bevy::prelude::{Entity, Query, With};

use crate::AnswerStore;
use crate::cards;
use crate::players;
use crate::sdk;
use crate::turns;

pub type PermanentsQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::Controller,
        &'static cards::CardDefinition,
        Option<&'static cards::EffectivePT>,
        Option<&'static cards::FaceDown>,
    ),
    With<cards::OnBattlefield>,
>;

#[derive(SystemParam, Clone, Copy)]
pub struct Game<'w, 's> {
    pub(crate) players: players::Players<'w, 's>,
    turn_state: Query<'w, 's, &'static turns::TurnState>,
    pub(crate) permanents: PermanentsQuery<'w, 's>,
    pub(crate) answers: Query<'w, 's, &'static AnswerStore>,
}

#[rustfmt::skip]
impl Game<'_, '_> {
    #[must_use]
    pub fn is_a_draw(&self) -> bool { self.players.is_a_draw_for_anyone() && self.players.still_in_the_game().is_empty() }

    #[must_use]
    pub fn is_over(&self) -> bool { self.players.has_anyone_won() || self.is_a_draw() }

    #[must_use]
    pub fn players_who_left(&self) -> Vec<players::PlayerId> { self.players.players_who_left() }
}

impl Game<'_, '_> {
    #[must_use]
    pub fn turn(&self) -> turns::TurnView<'_> {
        let Ok(state) = self.turn_state.single_inner() else {
            return turns::TurnView(None);
        };
        turns::TurnView(Some(state))
    }
}

impl Game<'_, '_> {
    #[must_use]
    pub fn priority_holder(&self) -> Option<players::PlayerView<'_, '_>> {
        let holder = self.turn_state.single_inner().ok()?.priority.holder?;
        Some(self.players.view(holder))
    }

    #[must_use]
    pub fn active_player(&self) -> Option<players::PlayerView<'_, '_>> {
        let active = self.turn_state.single_inner().ok()?.turn.active;
        if self.players.is_still_in_the_game(active) {
            Some(self.players.view(active))
        } else {
            None
        }
    }

    #[must_use]
    pub fn players_in_apnap_order(&self) -> Vec<players::PlayerId> {
        let Some(active) = self.active_player() else {
            return Vec::new();
        };
        let Ok(order) = self.players.turn_order.single_inner() else {
            return Vec::new();
        };
        order
            .starting_from(active.id)
            .filter(|candidate| self.players.is_still_in_the_game(*candidate))
            .collect()
    }
}

#[rustfmt::skip]
impl Game<'_, '_> {
    #[must_use]
    pub fn each_player<F>(&self, each: F) -> magic_vocabulary::logic::Outcome where F: Fn(players::PlayerView<'_, '_>) -> magic_vocabulary::logic::Outcome { self.players.still_in_the_game().into_iter().map(each).collect() }
}

#[atomic_delegates]
impl Game<'_, '_> {
    #[must_use]
    pub fn all(&self, filter: magic_vocabulary::logic::Filter) -> magic_vocabulary::logic::All {}

    #[must_use]
    pub fn ask(
        &self,
        question: &magic_vocabulary::logic::Question,
    ) -> Result<Vec<magic_vocabulary::terms::Card>, sdk::Waiting> {
    }
}

impl Game<'_, '_> {
    pub(crate) fn holds_condition(
        condition: &magic_vocabulary::logic::Condition,
        definition: &cards::CardDefinition,
        face_down: bool,
        power: Option<i32>,
        toughness: Option<i32>,
    ) -> bool {
        match condition {
            magic_vocabulary::logic::Condition::True => true,
            magic_vocabulary::logic::Condition::All(children) => children
                .iter()
                .all(|child| Self::holds_condition(child, definition, face_down, power, toughness)),
            magic_vocabulary::logic::Condition::Any(children) => children
                .iter()
                .any(|child| Self::holds_condition(child, definition, face_down, power, toughness)),
            magic_vocabulary::logic::Condition::Not(child) => {
                !Self::holds_condition(child, definition, face_down, power, toughness)
            }
            magic_vocabulary::logic::Condition::Has(component)
                if *component
                    == magic_vocabulary::logic::ComponentRef::of::<
                        magic_vocabulary::terms::OnBattlefield,
                    >() =>
            {
                true
            }
            magic_vocabulary::logic::Condition::CardType(card_type) => {
                face_down && *card_type == magic_vocabulary::terms::CardType::Creature
                    || definition.type_line.types.contains(card_type)
            }
            magic_vocabulary::logic::Condition::Supertype(supertype) => {
                !face_down && definition.type_line.supertypes.contains(supertype)
            }
            magic_vocabulary::logic::Condition::Subtype(subtype) => {
                !face_down && definition.type_line.subtypes.contains(subtype)
            }
            magic_vocabulary::logic::Condition::Color(color) => {
                definition.stated_colors.contains(color)
            }
            magic_vocabulary::logic::Condition::HasKeyword(keyword) => {
                !face_down && definition.keywords().any(|candidate| candidate.id == *keyword)
            }
            magic_vocabulary::logic::Condition::Characteristic(
                magic_vocabulary::terms::Characteristic::Toughness,
                comparison,
            ) => toughness.is_some_and(|t| Self::compared(t, comparison)),
            magic_vocabulary::logic::Condition::Characteristic(
                magic_vocabulary::terms::Characteristic::Power,
                comparison,
            ) => power.is_some_and(|p| Self::compared(p, comparison)),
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
#[path = "../tests/keywords/mod.rs"]
mod keyword_tests;

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::Game;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1, P2]);
        game.app.update();
        game.app
            .world_mut()
            .run_system_once(move |answers: Game| {
                assert_eq!(answers.active_player().map(|player| player.id), Some(p1.id));
                assert_eq!(answers.turn().step(), Some(turns::Step::PrecombatMain));
                assert!(answers.turn().is_first_turn());
                assert_eq!(
                    answers.priority_holder().map(|player| player.id),
                    Some(p1.id)
                );
            })
            .unwrap();
    }

    #[test]
    fn active_player_is_none_when_the_active_player_lost() -> TestResult {
        let (mut game, [p1, _p2, _p3]) = MockGame::new([P1.life(0), P2, P3]);
        game.play([p1.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: Game| {
                assert!(answers.active_player().is_none());
            })
            .unwrap();
        Ok(())
    }
}

use atomic_delegate_macros::{atomic_delegate, atomic_delegates};

use crate::Each;
use crate::basic;
use crate::basic::structs::{Permanent, PlayerSnapshot};
use crate::player::Player;
use crate::traits;
use magic_vocabulary::logic::{All, Filter, Outcome, Step};
use magic_vocabulary::terms;
use verdigris_plugin::GuestAnswer;
use verdigris_plugin::Waiting;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Game<'reads> {
    pub players: Vec<PlayerSnapshot>,
    pub active_player: Option<u32>,
    pub priority_holder: Option<u32>,
    pub step: Option<Step>,
    pub permanents: Vec<Permanent>,
    pub answers: Vec<GuestAnswer>,
    pub rule_id: terms::ChoiceId,
    #[serde(skip)]
    pub reads: Option<&'reads dyn traits::engine_reads::EngineReads>,
}

impl Default for Game<'_> {
    fn default() -> Self {
        Self {
            players: Vec::new(),
            active_player: None,
            priority_holder: None,
            step: None,
            permanents: Vec::new(),
            answers: Vec::new(),
            rule_id: terms::ChoiceId(""),
            reads: None,
        }
    }
}

impl std::fmt::Debug for Game<'_> {
    #[atomic_delegate(Game, Debug)]
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {}
}

impl PartialEq for Game<'_> {
    #[atomic_delegate(Game, PartialEq)]
    fn eq(&self, other: &Self) -> bool {}
}

impl Eq for Game<'_> {}

#[rustfmt::skip]
impl Game<'_> {
    #[must_use] pub fn priority_holder(&self) -> Option<Player> { self.priority_holder.and_then(|handle| self.player_of(handle)) }

    pub fn ask<Q>(&self, question: Q) -> Result<Q::Answer, Waiting> where Q: traits::ask_question::AskQuestion { question.ask(self) }
}

#[atomic_delegates]
impl Game<'_> {
    #[must_use]
    pub fn active_player(&self) -> Option<Player> {}

    #[must_use]
    pub fn player_of(&self, handle: u32) -> Option<Player> {}

    #[must_use]
    pub fn players_in_apnap_order(&self) -> Vec<terms::PlayerId> {}

    pub fn each_player<F>(&self, each: F) -> Outcome
    where
        F: Fn(Player) -> Outcome,
    {
    }

    #[must_use]
    pub fn all(&self, filter: Filter) -> All {}

    #[must_use]
    pub fn borrowed<'reads>(
        &self,
        reads: &'reads dyn traits::engine_reads::EngineReads,
    ) -> Game<'reads> {
    }
}

#[rustfmt::skip]
impl Game<'_> {
    #[must_use] pub fn each<S>(&self, subject: S) -> Each<S::Item> where S: traits::enumerable::Enumerable { subject.each(self) }
}

#[atomic_delegates]
impl Game<'_> {
    #[must_use]
    pub(crate) fn read_all(
        &self,
        filter: &Filter,
    ) -> Result<Vec<basic::structs::ObjectSnapshot>, verdigris_plugin::ReadError> {
    }
}

impl Game<'_> {
    pub(crate) fn read_players(&self) -> Result<Vec<PlayerSnapshot>, verdigris_plugin::ReadError> {
        let Some(reads) = self.reads else {
            return Ok(self.players.clone());
        };
        reads.read_players()
    }

    pub(crate) fn read_active_player(&self) -> Result<Option<u32>, verdigris_plugin::ReadError> {
        let Some(reads) = self.reads else {
            return Ok(self.active_player);
        };
        reads.read_active_player()
    }
}

impl Game<'_> {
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
            Condition::Characteristic(Characteristic::Loyalty, comparison) => {
                permanent.loyalty.is_some_and(|value| {
                    Self::compared(i32::try_from(value).unwrap_or(i32::MAX), comparison)
                })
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
                    counters: Vec::new(),
                },
                PlayerSnapshot {
                    handle: 2,
                    life: 7,
                    counters: Vec::new(),
                },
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

    #[test]
    fn guest_game_runs_the_legend_rule_and_reasks_with_the_answer() {
        use verdigris_plugin::traits::wasm_rule::WasmRule;
        use verdigris_plugin::{Call, GuestAnswer, Waiting};

        use crate::basic::structs::Permanent;
        use magic_vocabulary::CONTROLLER;
        use magic_vocabulary::logic::{Action, PutObjects};
        use magic_vocabulary::prelude::{GRAVEYARD, LEGENDARY, OWNER, permanent, put};
        use magic_vocabulary::terms::{CardName, CardType, Supertype};

        fn legend_rule(game: &Game) -> Result<magic_vocabulary::logic::Outcome, Waiting> {
            let copies = game
                .all(permanent() & LEGENDARY)
                .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
            let kept = game.ask(&CONTROLLER.choose(1, &copies))?;
            Ok(put(copies.except(&kept)).into(GRAVEYARD.of(OWNER)))
        }

        let isamaru = |handle: u32| Permanent {
            handle,
            names: vec![CardName::from("Isamaru, Hound of Konda")],
            controller: 1,
            owner: 1,
            face_down: false,
            types: vec![CardType::Creature],
            supertypes: vec![Supertype::Legendary],
            subtypes: Vec::new(),
            colors: Vec::new(),
            keywords: Vec::new(),
            power: Some(2),
            toughness: Some(2),
            loyalty: None,
            world_since: None,
        };
        let snapshot = Game {
            permanents: vec![isamaru(10), isamaru(11)],
            rule_id: magic_vocabulary::terms::ChoiceId("704.5j"),
            ..Game::default()
        };
        let run = |game: Game| {
            WasmRule::answer(
                legend_rule,
                Call {
                    events: Vec::new(),
                    game,
                },
            )
        };
        let waiting = run(snapshot.clone());
        assert_eq!(waiting.questions.len(), 1);
        assert_eq!(
            waiting.questions.first().map(|question| question.among.clone()),
            Some(vec![10, 11])
        );
        assert!(waiting.outcome.is_empty());
        let answered = Game {
            answers: vec![GuestAnswer {
                id: magic_vocabulary::terms::ChoiceId("704.5j"),
                player: 1,
                among: vec![10, 11],
                chosen: vec![10],
            }],
            ..snapshot
        };
        let reply = run(answered);
        assert_eq!(reply.questions.len(), 0);
        assert_eq!(
            reply.outcome.actions,
            vec![Action::Put {
                objects: PutObjects::Cards(vec![Entity::from_bits(11)]),
                zone: GRAVEYARD.of(OWNER),
            }]
        );
    }
}

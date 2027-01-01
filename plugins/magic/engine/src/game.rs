use atomic_delegate_macros::{atomic_delegate, atomic_delegates};

use crate::Each;
use crate::basic::structs::{ObjectSnapshot, PlayerSnapshot};
use crate::player::Player;
use crate::traits;
use magic_vocabulary::logic::{All, Filter, Step};
use magic_vocabulary::terms;
use verdigris_plugin::GuestAnswer;
use verdigris_plugin::Waiting;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Game<'reads> {
    pub step: Option<Step>,
    pub answers: Vec<GuestAnswer>,
    pub rule_id: terms::ChoiceId,
    #[serde(skip)]
    pub reads: Option<&'reads dyn traits::engine_reads::EngineReads>,
}

impl Default for Game<'_> {
    fn default() -> Self {
        Self {
            step: None,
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
    pub fn ask<Q>(&self, question: Q) -> Result<Q::Answer, Waiting> where Q: traits::ask_question::AskQuestion { question.ask(self) }

    #[must_use] pub fn each<S>(&self, subject: S) -> Each<S::Item> where S: traits::enumerable::Enumerable { subject.each(self) }
}

#[atomic_delegates]
impl Game<'_> {
    #[must_use]
    pub fn active_player(&self) -> Option<Player> {}

    #[must_use]
    pub fn all(&self, filter: Filter) -> All {}

    #[must_use]
    pub fn borrowed<'reads>(
        &self,
        reads: &'reads dyn traits::engine_reads::EngineReads,
    ) -> Game<'reads> {
    }
}

impl Game<'_> {
    pub(crate) fn read_players(&self) -> Result<Vec<PlayerSnapshot>, verdigris_plugin::ReadError> {
        let Some(reads) = self.reads else {
            return Err(Self::nothing_to_read());
        };
        reads.read_players()
    }

    pub(crate) fn read_active_player(&self) -> Result<Option<u32>, verdigris_plugin::ReadError> {
        let Some(reads) = self.reads else {
            return Err(Self::nothing_to_read());
        };
        reads.read_active_player()
    }

    pub(crate) fn read_all(
        &self,
        filter: Filter,
    ) -> Result<Vec<ObjectSnapshot>, verdigris_plugin::ReadError> {
        let Some(reads) = self.reads else {
            return Err(Self::nothing_to_read());
        };
        reads.read_all(filter)
    }
}

#[rustfmt::skip]
impl Game<'_> {
    pub(crate) fn nothing_to_read() -> verdigris_plugin::ReadError { verdigris_plugin::ReadError::Failed(String::from("this game has no engine behind it")) }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::{FixedReads, Game, PlayerSnapshot};

    #[test]
    fn test_usage() {
        let reads = FixedReads {
            players: vec![PlayerSnapshot {
                handle: 2,
                life: 7,
                counters: Vec::new(),
            }],
            active_player: Some(2),
            ..FixedReads::default()
        };
        let game = Game::default().borrowed(&reads);
        let active = game.active_player().unwrap();
        assert_eq!(*active.id, Entity::from_bits(2));
        assert_eq!(active.life(), 7);
        assert_eq!(Game::default().active_player(), None);
    }
    #[test]
    fn guest_game_runs_the_legend_rule_and_reasks_with_the_answer() {
        use verdigris_plugin::traits::wasm_rule::WasmRule;
        use verdigris_plugin::{Call, GuestAnswer, Waiting};

        use crate::ObjectSnapshot;
        use magic_vocabulary::CONTROLLER;
        use magic_vocabulary::logic::{Action, PutObjects};
        use magic_vocabulary::prelude::{GRAVEYARD, LEGENDARY, OWNER, permanent, put};
        use magic_vocabulary::terms::CardName;

        fn legend_rule(game: &Game) -> Result<magic_vocabulary::logic::Outcome, Waiting> {
            let copies = game
                .all(permanent() & LEGENDARY)
                .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
            let kept = game.ask(&CONTROLLER.choose(1, &copies))?;
            Ok(put(copies.except(&kept)).into(GRAVEYARD.of(OWNER)))
        }

        let isamaru = |handle: u32| ObjectSnapshot {
            handle,
            names: vec![CardName::from("Isamaru, Hound of Konda")],
            controller: 1,
            toughness: Some(2),
            loyalty: None,
            world_since: None,
            tapped: false,
        };
        let reads = FixedReads {
            objects: vec![isamaru(10), isamaru(11)],
            ..FixedReads::default()
        };
        let snapshot = Game {
            rule_id: magic_vocabulary::terms::ChoiceId("704.5j"),
            ..Game::default()
        };
        let run = |game: Game| {
            let borrowed = game.borrowed(&reads);
            WasmRule::answer(
                |_: &Game| legend_rule(&borrowed),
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

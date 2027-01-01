use bevy::prelude::ParamSet;
use verdigris_plugin::GuestQuestion;

use crate::players;
use crate::plugins::{
    self, Actor, GameSnapshot, SnapshotReads, WasmRule, traits::into_outcome::IntoOutcome,
};
use crate::rules;

pub fn borrowed_game_rule<F, Out>(
    mut rule: F,
    cause: &'static str,
    id: &'static str,
) -> impl FnMut(ParamSet<(GameSnapshot, Actor)>) + Send + 'static
where
    F: FnMut(&magic_engine::Game) -> Out + Send + 'static,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let mut asked: Vec<plugins::PendingQuestion> = Vec::new();
    move |mut sets: ParamSet<(GameSnapshot, Actor)>| {
        let reads = SnapshotReads::new(sets.p0());
        let game = magic_engine::Game::default().borrowed(&reads);
        let (outcome, questions) = rule(&game).into_outcome();
        let by_entity = reads.by_entity.into_inner();
        let by_handle = reads.by_handle.into_inner();
        let next_handle = reads.next_handle.into_inner();
        let guest = WasmRule {
            id: String::from("native-borrowed-game-rule"),
            module: None,
            fuel: 0,
            rule: String::new(),
            handle_by_player: by_entity
                .iter()
                .map(|(entity, handle)| (players::PlayerId(*entity), *handle))
                .collect(),
            player_by_handle: by_handle
                .iter()
                .map(|(handle, entity)| (*handle, players::PlayerId(*entity)))
                .collect(),
            next_handle,
            name_budget_left: 0,
            last_questions: Vec::new(),
            errors: Vec::new(),
        };
        let translated = match guest.translate_outcome(&outcome) {
            Ok(translated) => translated,
            Err(error) => {
                bevy::log::error!(target: "verdigris::plugin", "{cause} native borrowed game rule ({id}): {error}");
                return;
            }
        };
        let mut guest_questions = Vec::new();
        let mut fitting = true;
        for question in &questions {
            match (
                u32::try_from(question.player.to_bits()),
                question
                    .among
                    .iter()
                    .map(|entity| u32::try_from(entity.to_bits()))
                    .collect::<Result<Vec<u32>, _>>(),
            ) {
                (Ok(player), Ok(among)) => guest_questions.push(GuestQuestion {
                    id: question.id,
                    player,
                    count: question.count,
                    among,
                }),
                _ => fitting = false,
            }
        }
        if !fitting {
            bevy::log::error!(target: "verdigris::plugin", "{cause} native borrowed game rule ({id}): a question handle does not fit");
            return;
        }
        let translated_questions = match guest.translate_questions(guest_questions) {
            Ok(translated) => translated,
            Err(error) => {
                bevy::log::error!(target: "verdigris::plugin", "{cause} native borrowed game rule ({id}): {error}");
                return;
            }
        };
        if translated_questions.is_empty() && !asked.is_empty() {
            sets.p0().forget_asked(&asked);
        }
        asked.clone_from(&translated_questions);
        sets.p1().carry_outcome((translated, translated_questions), rules::EventId(cause));
    }
}

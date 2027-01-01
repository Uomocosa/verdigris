use bevy::prelude::ParamSet;
use verdigris_plugin::GuestQuestion;

use crate::players;
use crate::plugins::{
    self, Actor, GameRuleState, GameSnapshot, SnapshotReads, WasmRule,
    traits::into_outcome::IntoOutcome,
};
use crate::rules;

pub fn run_game_rule<F, Out>(
    mut sets: ParamSet<(GameSnapshot, Actor)>,
    rule: &mut F,
    state: &mut GameRuleState,
    cause: &'static str,
    id: &'static str,
) -> Vec<plugins::PendingQuestion>
where
    F: FnMut(&magic_engine::Game) -> Out,
    Out: IntoOutcome + Send + Sync + 'static,
{
    let (by_entity, by_handle, next_handle, asked) = state;
    let reads = SnapshotReads::new(sets.p0());
    *reads.by_entity.borrow_mut() = std::mem::take(by_entity);
    *reads.by_handle.borrow_mut() = std::mem::take(by_handle);
    *reads.next_handle.borrow_mut() = *next_handle;
    let sent = reads.snapshot.sent_game(
        &mut |entity| reads.handle_for(entity),
        magic_vocabulary::terms::ChoiceId(id),
    );
    let (outcome, questions) = rule(&sent.borrowed(&reads)).into_outcome();
    *by_entity = reads.by_entity.into_inner();
    *by_handle = reads.by_handle.into_inner();
    *next_handle = reads.next_handle.into_inner();
    let guest = WasmRule {
        id: String::from("native-game-rule"),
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
        next_handle: *next_handle,
        name_budget_left: 0,
        last_questions: Vec::new(),
        errors: Vec::new(),
    };
    let translated = match guest.translate_outcome(&outcome) {
        Ok(translated) => translated,
        Err(error) => {
            bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: {error}");
            return Vec::new();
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
        bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: a question handle does not fit");
        return Vec::new();
    }
    let translated_questions = match guest.translate_questions(guest_questions) {
        Ok(translated) => translated,
        Err(error) => {
            bevy::log::error!(target: "verdigris::plugin", "{cause} native game rule: {error}");
            return Vec::new();
        }
    };
    if translated_questions.is_empty() && !asked.is_empty() {
        sets.p0().forget_asked(asked);
    }
    asked.clone_from(&translated_questions);
    sets.p1().carry_outcome(
        (translated, translated_questions.clone()),
        rules::EventId(cause),
    );
    translated_questions
}

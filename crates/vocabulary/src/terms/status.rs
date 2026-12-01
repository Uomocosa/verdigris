use crate::terms;
use bevy::ecs::query::{Has, QueryData};

/// The query filter for a player's result in the game.
#[derive(QueryData)]
#[query_data(derive(Clone, Copy))]
pub struct Status {
    pub has_left_the_game: Has<terms::LeftTheGame>,
    pub has_won: Has<terms::Won>,
    pub has_lost: Has<terms::Lost>,
    pub is_game_a_draw: Has<terms::GameIsADraw>,
}

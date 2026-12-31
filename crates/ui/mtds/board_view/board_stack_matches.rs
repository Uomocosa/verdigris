use crate::views;

pub fn board_stack_matches(
    board: &verdigris_server::View,
    clickable: &views::Clickable,
    stack_id: u64,
) -> bool {
    board.stack.iter().any(|item| item.id == stack_id)
        && clickable.move_number.is_some_and(|number| {
            board.moves.iter().any(|candidate| {
                candidate.number == number && candidate.target_stack == Some(stack_id)
            })
        })
}

// no test_usage necessary

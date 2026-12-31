use crate::BoardView;

pub fn divide_damage_by_clicks(board: &mut BoardView, wanted: &[(&str, u32)]) {
    let damage_move = |board: &BoardView, name: &str| {
        let found = board
            .view
            .moves
            .iter()
            .filter(|candidate| candidate.kind == verdigris_server::MoveKind::Damage)
            .find(|candidate| {
                candidate.damage_receiver_card.is_some_and(|id| {
                    board
                        .view
                        .players
                        .iter()
                        .flat_map(|player| player.battlefield.iter())
                        .any(|card| card.id == id && card.name() == name)
                })
            })
            .map(|candidate| candidate.number);
        let Some(number) = found else {
            panic!("a damage move onto {name}");
        };
        number
    };
    for _ in 0..10 {
        for (name, amount) in wanted {
            for _ in 0..30 {
                let number = damage_move(board, name);
                let current = board.damage_amount(number);
                if current == *amount {
                    break;
                }
                let label = if current < *amount {
                    format!("{name} plus")
                } else {
                    format!("{name} minus")
                };
                let before = current;
                board.click_by_name(&label).expect("adjusting the divided damage");
                if board.damage_amount(number) == before {
                    break;
                }
            }
        }
        if board.damage_left() == 0 {
            break;
        }
    }
    assert_eq!(board.damage_left(), 0, "all damage is assigned");
    board.click_by_name("Done").expect("confirming the divided damage");
}

#[cfg(test)]
mod tests {
    use crate::testing;

    #[test]
    fn test_usage() {
        let mut board = testing::damage_board();
        testing::divide_damage_by_clicks(&mut board, &[("Giant Spider", 4), ("Grizzly Bears", 2)]);
        assert_eq!(board.damage_left(), 0, "all damage is assigned");
    }
}

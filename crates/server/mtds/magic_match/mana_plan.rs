use bevy::prelude::Entity;
use verdigris_rule_engine::actions;
use verdigris_rule_engine::cards::{Color, ManaSymbol, ManaType};

use crate::{BoardSnapshot, MagicMatch, MatchError};

pub fn mana_plan(
    game: &MagicMatch,
    board: &BoardSnapshot,
    seat: u32,
    cost: &[ManaSymbol],
) -> Result<Vec<(Entity, ManaType)>, MatchError> {
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let Some(seat_player) = game.host.players.get(seat_index).copied() else {
        return Err(MatchError::WrongSeat);
    };
    let pool = game.host.game.mana_pool(seat_player);
    let mut counts = [
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ];
    let color_index = |color: Color| match color {
        Color::White => 0,
        Color::Blue => 1,
        Color::Black => 2,
        Color::Red => 3,
        Color::Green => 4,
    };
    let mut slots: Vec<Vec<usize>> = Vec::new();
    for symbol in cost {
        match symbol {
            ManaSymbol::Generic(amount) => {
                for _ in 0..*amount {
                    slots.push(vec![0, 1, 2, 3, 4, 5]);
                }
            }
            ManaSymbol::White => slots.push(vec![0]),
            ManaSymbol::Blue => slots.push(vec![1]),
            ManaSymbol::Black => slots.push(vec![2]),
            ManaSymbol::Red => slots.push(vec![3]),
            ManaSymbol::Green => slots.push(vec![4]),
            ManaSymbol::Colorless => slots.push(vec![5]),
            ManaSymbol::Hybrid(one, other) | ManaSymbol::PhyrexianHybrid(one, other) => {
                slots.push(vec![color_index(*one), color_index(*other)]);
            }
            ManaSymbol::ColorlessHybrid(color)
            | ManaSymbol::Phyrexian(color)
            | ManaSymbol::TwoHybrid(color)
            | ManaSymbol::Half(Some(color)) => {
                slots.push(vec![5, color_index(*color)]);
            }
            ManaSymbol::Snow | ManaSymbol::Half(None) => slots.push(vec![0, 1, 2, 3, 4, 5]),
            ManaSymbol::Variable(_) | ManaSymbol::Infinity => {}
        }
    }
    slots.sort_by_key(Vec::len);
    let mut sources: Vec<(Entity, ManaType)> = Vec::new();
    for offer in game.mana_moves(board, seat) {
        if let actions::Action::ActivateManaAbility { source, produces } = offer.action {
            sources.push((source, produces));
        }
    }
    let source_index = |produces: ManaType| match produces {
        ManaType::Color(color) => color_index(color),
        ManaType::Colorless => 5,
    };
    let mut used: Vec<bool> = vec![false; sources.len()];
    let mut plan: Vec<(Entity, ManaType)> = Vec::new();
    let mut missing: u32 = 0;
    for slot in &slots {
        let mut paid = false;
        for index in slot {
            if counts.get(*index).copied().unwrap_or(0) > 0 {
                if let Some(count) = counts.get_mut(*index) {
                    *count = count.saturating_sub(1);
                }
                paid = true;
                break;
            }
        }
        if paid {
            continue;
        }
        for (position, (source, produces)) in sources.iter().enumerate() {
            if used.get(position).copied().unwrap_or(true)
                || !slot.contains(&source_index(*produces))
            {
                continue;
            }
            if let Some(flag) = used.get_mut(position) {
                *flag = true;
            }
            plan.push((*source, *produces));
            paid = true;
            break;
        }
        if !paid {
            missing = missing.saturating_add(1);
        }
    }
    if missing > 0 {
        return Err(MatchError::Refused(format!(
            "Tap {missing} more mana first"
        )));
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::cards::ManaSymbol;

    use crate::{GameFormat, MagicMatch};

    use super::mana_plan;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(
            mana_plan(&game, &board, 0, &[ManaSymbol::Green]),
            Err(crate::MatchError::Refused(
                "Tap 1 more mana first".to_owned()
            ))
        );
        assert_eq!(
            mana_plan(&game, &board, 0, &[ManaSymbol::Infinity]),
            Ok(Vec::new())
        );
    }
}

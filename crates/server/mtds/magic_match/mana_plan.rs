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
    let any = [
        ManaType::Color(Color::White),
        ManaType::Color(Color::Blue),
        ManaType::Color(Color::Black),
        ManaType::Color(Color::Red),
        ManaType::Color(Color::Green),
        ManaType::Colorless,
    ];
    let mut slots: Vec<Vec<ManaType>> = Vec::new();
    for symbol in cost {
        match symbol {
            ManaSymbol::Generic(amount) => slots.extend((0..*amount).map(|_| any.to_vec())),
            ManaSymbol::White => slots.push(vec![ManaType::Color(Color::White)]),
            ManaSymbol::Blue => slots.push(vec![ManaType::Color(Color::Blue)]),
            ManaSymbol::Black => slots.push(vec![ManaType::Color(Color::Black)]),
            ManaSymbol::Red => slots.push(vec![ManaType::Color(Color::Red)]),
            ManaSymbol::Green => slots.push(vec![ManaType::Color(Color::Green)]),
            ManaSymbol::Colorless => slots.push(vec![ManaType::Colorless]),
            ManaSymbol::Hybrid(one, other) | ManaSymbol::PhyrexianHybrid(one, other) => {
                slots.push(vec![ManaType::Color(*one), ManaType::Color(*other)]);
            }
            ManaSymbol::ColorlessHybrid(color)
            | ManaSymbol::Phyrexian(color)
            | ManaSymbol::TwoHybrid(color)
            | ManaSymbol::Half(Some(color)) => {
                slots.push(vec![ManaType::Colorless, ManaType::Color(*color)]);
            }
            ManaSymbol::Snow | ManaSymbol::Half(None) => slots.push(any.to_vec()),
            ManaSymbol::Variable(_) | ManaSymbol::Infinity => {}
        }
    }
    slots.sort_by_key(Vec::len);
    let mut lands: Vec<(Entity, Vec<ManaType>)> = Vec::new();
    for offer in game.mana_moves(board, seat) {
        if let actions::Action::ActivateManaAbility { source, produces } = offer.action {
            match lands.iter_mut().find(|(land, _)| *land == source) {
                Some((_, makes)) => makes.push(produces),
                None => lands.push((source, vec![produces])),
            }
        }
    }
    lands.sort_by_key(|(_, makes)| makes.len());
    let mut sources: Vec<(Option<Entity>, Vec<ManaType>)> = Vec::new();
    let amounts = [
        pool.white,
        pool.blue,
        pool.black,
        pool.red,
        pool.green,
        pool.colorless,
    ];
    for (mana, amount) in any.into_iter().zip(amounts) {
        sources.extend((0..amount).map(|_| (None, vec![mana])));
    }
    sources.extend(lands.into_iter().map(|(land, makes)| (Some(land), makes)));
    let fits: Vec<Vec<usize>> = slots
        .iter()
        .map(|slot| {
            (0..sources.len())
                .filter(|source| {
                    sources
                        .get(*source)
                        .is_some_and(|(_, makes)| makes.iter().any(|mana| slot.contains(mana)))
                })
                .collect()
        })
        .collect();
    let mut paid_by: Vec<Option<usize>> = vec![None; sources.len()];
    let missing = (0..slots.len())
        .filter(|slot| !MagicMatch::assign_mana_source(*slot, &fits, &mut Vec::new(), &mut paid_by))
        .count();
    if missing > 0 {
        return Err(MatchError::Refused(format!(
            "Tap {missing} more mana first"
        )));
    }
    Ok(sources
        .iter()
        .zip(&paid_by)
        .filter_map(|((land, makes), slot)| {
            let slot = slots.get((*slot)?)?;
            let mana = makes.iter().find(|mana| slot.contains(mana))?;
            Some(((*land)?, *mana))
        })
        .collect())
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

    #[test]
    fn a_two_color_land_pays_one_mana_and_is_kept_for_the_color_only_it_makes() {
        use verdigris_rule_engine::testing::{ISLAND, P1, P2, TUNDRA};
        let mut game = MagicMatch::from_prepared(
            1,
            verdigris_rule_engine::turns::Step::PrecombatMain,
            [P1.battlefield([TUNDRA, ISLAND]), P2],
        );
        let board = game.host.snapshot(0);
        let plan = |cost: &[ManaSymbol]| mana_plan(&game, &board, 0, cost).map(|plan| plan.len());
        assert_eq!(plan(&[ManaSymbol::Blue, ManaSymbol::White]), Ok(2));
        assert!(plan(&[ManaSymbol::Generic(1), ManaSymbol::White, ManaSymbol::Blue]).is_err());
    }
}

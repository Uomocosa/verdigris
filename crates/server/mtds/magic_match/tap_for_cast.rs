use bevy::prelude::Entity;
use verdigris_rule_engine::actions;

use crate::{MagicMatch, MatchError};

pub fn tap_for_cast(
    game: &mut MagicMatch,
    seat: u32,
    spell: Entity,
    form: actions::CastForm,
) -> Result<(), MatchError> {
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let Some(seat_player) = game.host.players.get(seat_index).copied() else {
        return Err(MatchError::WrongSeat);
    };
    let board = game.host.snapshot(seat_index);
    let Some(cost) = game.spell_cost(&board, seat, spell, form) else {
        return Err(MatchError::Refused(
            "That spell is not yours to cast".to_owned(),
        ));
    };
    let plan = game.mana_plan(&board, seat, &cost)?;
    for (source, produces) in plan {
        if game
            .host
            .submit(
                seat_player,
                actions::Action::ActivateManaAbility { source, produces },
            )
            .is_some()
        {
            return Err(MatchError::Refused(
                "That mana cannot be made now".to_owned(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions::CastForm;

    use crate::{GameFormat, MagicMatch};

    use super::tap_for_cast;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let seat = game.starting_seat;
        assert_eq!(
            tap_for_cast(&mut game, seat, Entity::PLACEHOLDER, CastForm::Normal),
            Err(crate::MatchError::Refused(
                "That spell is not yours to cast".to_owned()
            ))
        );
    }
}

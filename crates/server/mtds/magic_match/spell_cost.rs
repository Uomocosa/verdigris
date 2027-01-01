use bevy::prelude::Entity;
use verdigris_rule_engine::actions::CastForm;
use verdigris_rule_engine::cards::ManaSymbol;

use crate::{BoardSnapshot, MagicMatch};

pub fn spell_cost(
    game: &mut MagicMatch,
    board: &BoardSnapshot,
    seat: u32,
    spell: Entity,
    form: CastForm,
) -> Option<Vec<ManaSymbol>> {
    let seat_index = usize::try_from(seat).unwrap_or(0);
    let alternative = match form {
        CastForm::Alternative(id, instance) => Some((id, instance)),
        CastForm::FaceDown(id)
        | CastForm::Bestowed(id)
        | CastForm::BackFace(id)
        | CastForm::Prototype(id)
        | CastForm::Mutating(id) => Some((id, 0)),
        CastForm::Normal | CastForm::SplitHalf(_) | CastForm::Fused => None,
    };
    if let Some((id, instance)) = alternative {
        let player = game.host.players.get(seat_index).copied()?;
        let caster = verdigris_rule_engine::players::PlayerId(Entity::from(player));
        return game.host.game.read_rules(|answers, _legal| {
            answers
                .rules
                .usable_alternative_costs(spell, caster)
                .into_iter()
                .find(|cost| cost.id == id && cost.instance == instance)
                .map(|cost| cost.pay.mana.printed_symbols())
        })?;
    }
    let own = board.players.get(seat_index)?;
    own.hand
        .iter()
        .chain(own.graveyard.iter())
        .chain(own.battlefield.iter())
        .chain(own.command_zone.iter())
        .chain(own.exile.iter())
        .find(|card| card.entity == spell)
        .map(|card| card.cost_now.clone().unwrap_or_else(|| card.mana_cost()))
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions::CastForm;
    use verdigris_rule_engine::testing::{FOREST, MockGame, P1, P2, ZOETIC_CAVERN};

    use crate::{EngineHost, GameFormat, MagicMatch};

    use super::spell_cost;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(
            spell_cost(&mut game, &board, 0, Entity::PLACEHOLDER, CastForm::Normal),
            None
        );
    }

    #[test]
    fn a_morph_card_is_offered_face_down_only_for_its_three_mana() {
        for (lands, offered) in [(2_usize, false), (3, true)] {
            let (engine, players) = MockGame::new([
                P1.battlefield(vec![FOREST; lands]).hand([ZOETIC_CAVERN]),
                P2,
            ]);
            let host = EngineHost {
                game: engine,
                players,
            };
            let mut game = MagicMatch::from_engine_host(host, 0);
            let view = game.view(0);
            let cast = view.moves.iter().find(|made| made.text == "Cast Zoetic Cavern with morph");
            assert_eq!(cast.is_some(), offered, "{lands} lands: {:?}", view.moves);
            if let Some(cast) = cast {
                game.take(0, view.revision, &[cast.number], &[]).expect("paid with three lands");
                assert_eq!(game.view(0).stack.len(), 1);
            }
        }
    }
}

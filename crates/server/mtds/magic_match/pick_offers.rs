use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn pick_offers(
    game: &MagicMatch,
    board: &BoardSnapshot,
    pick: &actions::PickChoice,
    legal: &actions::LegalActions,
) -> Vec<ChoiceOffer> {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    let source_name =
        pick.source.map_or_else(|| "it".to_owned(), |source| game.thing_name(board, source));
    for (action, legality) in &legal.actions {
        if *legality != rules::Legality::Legal {
            continue;
        }
        let actions::Action::Choose(picked) = action else {
            continue;
        };
        let Some(entity) = picked.first().copied() else {
            continue;
        };
        let target_name = game.thing_name(board, entity);
        let text = if *pick.id == *verdigris_rule_engine::CHOOSE_TARGETS {
            format!("Choose {target_name} as target for {source_name}")
        } else if (*pick.id).contains("discard") {
            format!("Discard {target_name}")
        } else {
            format!("Choose {target_name}")
        };
        let player_seat = board
            .players
            .iter()
            .position(|player| player.id == entity)
            .map(|seat| u32::try_from(seat).unwrap_or(u32::MAX));
        let stack_item = board.stack.iter().find(|item| item.entity == entity);
        let stack_card = stack_item.and_then(|item| item.card);
        offers.push(ChoiceOffer {
            prepared: PreparedMove::Pick(entity),
            text,
            card: if player_seat.is_some() {
                None
            } else if let Some(card) = stack_card {
                Some(card.to_bits())
            } else if stack_item.is_some() {
                None
            } else {
                Some(entity.to_bits())
            },
            kind: MoveKind::Target,
            target_player: player_seat,
            target_stack: stack_item.map(|item| item.entity.to_bits()),
            damage_source: None,
            damage_receiver_card: None,
            damage_receiver_player: None,
            damage_total: None,
        });
    }
    offers
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use bevy::prelude::Entity;
    use verdigris_rule_engine::actions;

    use crate::{GameFormat, MagicMatch};

    use super::pick_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        let pick = actions::PickChoice {
            id: verdigris_rule_engine::actions::ChoiceId("may"),
            player: verdigris_rule_engine::players::PlayerId(Entity::PLACEHOLDER),
            source: None,
            among: actions::Candidates::Fixed(BTreeSet::new()),
            count: actions::Count::up_to(1),
            ordered: false,
        };
        assert_eq!(
            pick_offers(&game, &board, &pick, &actions::LegalActions::default()),
            Vec::new()
        );
    }
}

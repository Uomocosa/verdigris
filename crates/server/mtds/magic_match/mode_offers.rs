use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn mode_offers(
    game: &MagicMatch,
    board: &BoardSnapshot,
    modes: &actions::ModeChoice,
    legal: &actions::LegalActions,
) -> Vec<ChoiceOffer> {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    let source_name = game.thing_name(board, modes.source);
    for (action, legality) in &legal.actions {
        if *legality != rules::Legality::Legal {
            continue;
        }
        let actions::Action::ChooseModes(picked) = action else {
            continue;
        };
        let Some(mode) = picked.first().copied() else {
            continue;
        };
        let definition =
            game.host.game.get::<verdigris_rule_engine::cards::CardDefinition>(modes.source);
        let text = definition
            .as_ref()
            .and_then(|definition| MagicMatch::mode_text(definition, &source_name, mode))
            .unwrap_or_else(|| format!("Choose mode {} for {source_name}", mode.saturating_add(1)));
        offers.push(ChoiceOffer {
            prepared: PreparedMove::Mode(mode),
            text,
            card: Some(modes.source.to_bits()),
            kind: MoveKind::Mode,
            target_player: None,
            target_stack: None,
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

    use super::mode_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        let modes = verdigris_rule_engine::actions::ModeChoice {
            player: verdigris_rule_engine::players::PlayerId(Entity::PLACEHOLDER),
            source: Entity::PLACEHOLDER,
            legal: BTreeSet::new(),
            total: 0,
            count: verdigris_rule_engine::actions::Count::exactly(1),
        };
        assert_eq!(
            mode_offers(&game, &board, &modes, &actions::LegalActions::default()),
            Vec::new()
        );
    }
}

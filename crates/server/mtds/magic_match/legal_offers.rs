use verdigris_rule_engine::actions;
use verdigris_rule_engine::rules;

use crate::magic_match::{ChoiceOffer, PreparedMove};
use crate::{BoardSnapshot, MagicMatch, MoveKind};

pub fn legal_offers(
    game: &mut MagicMatch,
    board: &BoardSnapshot,
    seat: u32,
    legal: &actions::LegalActions,
) -> (Vec<ChoiceOffer>, bool, bool) {
    let mut offers: Vec<ChoiceOffer> = Vec::new();
    let mut has_pass = false;
    let mut has_concede = false;
    for (action, legality) in &legal.actions {
        if *legality != rules::Legality::Legal {
            continue;
        }
        match action {
            actions::Action::Play(card) => offers.push(ChoiceOffer {
                prepared: PreparedMove::Action(action.clone()),
                text: format!("Play {}", game.display_name(board, *card)),
                card: Some(card.to_bits()),
                kind: MoveKind::Play,
                target_player: None,
                target_stack: None,
                damage_source: None,
                damage_receiver_card: None,
                damage_receiver_player: None,
                damage_total: None,
            }),
            actions::Action::Cast { spell, form } => {
                let payable = game
                    .spell_cost(board, seat, *spell, *form)
                    .is_some_and(|cost| game.mana_plan(board, seat, &cost).is_ok());
                if payable {
                    let way = match form {
                        actions::CastForm::Alternative(id, _)
                        | actions::CastForm::FaceDown(id)
                        | actions::CastForm::Bestowed(id)
                        | actions::CastForm::BackFace(id)
                        | actions::CastForm::Prototype(id)
                        | actions::CastForm::Mutating(id) => {
                            let name = id.rsplit('/').next().unwrap_or_default();
                            format!(" with {}", name.replace('_', " "))
                        }
                        _ => String::new(),
                    };
                    offers.push(ChoiceOffer {
                        prepared: PreparedMove::Action(action.clone()),
                        text: format!("Cast {}{way}", game.display_name(board, *spell)),
                        card: Some(spell.to_bits()),
                        kind: MoveKind::Cast,
                        target_player: None,
                        target_stack: None,
                        damage_source: None,
                        damage_receiver_card: None,
                        damage_receiver_player: None,
                        damage_total: None,
                    });
                }
            }
            actions::Action::ActivateAbility { source, .. } => offers.push(ChoiceOffer {
                prepared: PreparedMove::Action(action.clone()),
                text: format!("Activate {}", game.display_name(board, *source)),
                card: Some(source.to_bits()),
                kind: MoveKind::Ability,
                target_player: None,
                target_stack: None,
                damage_source: None,
                damage_receiver_card: None,
                damage_receiver_player: None,
                damage_total: None,
            }),
            actions::Action::PassPriority => has_pass = true,
            actions::Action::Concede => has_concede = true,
            _ => {}
        }
    }
    (offers, has_pass, has_concede)
}

#[cfg(test)]
mod tests {
    use crate::{GameFormat, MagicMatch};

    use super::legal_offers;

    #[test]
    fn test_usage() {
        let decks = vec!["Green-Red".to_owned(), "Blue-Black".to_owned()];
        let mut game = MagicMatch::new(GameFormat::OneVsOne, &decks, 7).expect("a ready game");
        let board = game.host.snapshot(0);
        assert_eq!(
            legal_offers(
                &mut game,
                &board,
                0,
                &verdigris_rule_engine::actions::LegalActions::default()
            ),
            (Vec::new(), false, false)
        );
    }
}

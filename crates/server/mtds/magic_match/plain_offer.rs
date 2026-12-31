use crate::MoveKind;
use crate::magic_match::{ChoiceOffer, PreparedMove};

pub const fn plain_offer(
    prepared: PreparedMove,
    text: String,
    card: Option<u64>,
    kind: MoveKind,
) -> ChoiceOffer {
    ChoiceOffer {
        prepared,
        text,
        card,
        kind,
        target_player: None,
        target_stack: None,
        damage_source: None,
        damage_receiver_card: None,
        damage_receiver_player: None,
        damage_total: None,
    }
}

#[cfg(test)]
mod tests {
    use verdigris_rule_engine::actions;

    use crate::magic_match::PreparedMove;
    use crate::{GameFormat, MagicMatch, MoveKind};

    use super::plain_offer;

    #[test]
    fn test_usage() {
        let game = MagicMatch::new(
            GameFormat::OneVsOne,
            &["Green-Red".to_owned(), "Blue-Black".to_owned()],
            7,
        )
        .expect("a ready game");
        let _ = &game;
        let offer = plain_offer(
            PreparedMove::Action(actions::Action::Concede),
            "Concede".to_owned(),
            None,
            MoveKind::Concede,
        );
        assert_eq!(offer.kind, MoveKind::Concede);
        assert_eq!(offer.target_player, None);
    }
}

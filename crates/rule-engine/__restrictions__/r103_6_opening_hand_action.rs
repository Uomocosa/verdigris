use crate::HAND as HAND_ZONE;
use crate::rules::prelude::*;

/// 103.6. Some cards allow a player to take actions with them from their opening hand. Once
/// the mulligan process (see rule 103.5) is complete, the starting player may take any such
/// actions in any order. Then each other player in turn order may do the same.
pub fn r103_6_opening_hand_action() -> Vec<rules::Restriction> {
    vec![
        forbid(
            !rules::Hooked::<OpeningHandAction>::CARD
                .is_in(HAND_ZONE.of(rules::Hooked::<OpeningHandAction>::PLAYER)),
        )
        .citing(opening_hand_action::NOT_IN_OPENING_HAND),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::cross_checks;
    use crate::datalog;
    use crate::players;

    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r103_6_opening_hand_action();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, opening_hand_action::NOT_IN_OPENING_HAND);
        assert_eq!(
            restrictions[0].condition,
            !!rules::Hooked::<OpeningHandAction>::CARD
                .is_in(HAND_ZONE.of(rules::Hooked::<OpeningHandAction>::PLAYER))
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(rules::Hooked::<OpeningHandAction>::ID, X, Y, opening_hand_action::NOT_IN_OPENING_HAND)
                <- candidate(rules::Hooked::<OpeningHandAction>::ID, X, Y), !in_zone(X, HAND, Y),
                   !waived(rules::Hooked::<OpeningHandAction>::ID, X, Y, opening_hand_action::NOT_IN_OPENING_HAND)
        ];
        assert_datalog!(r103_6_opening_hand_action(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [in_hand] = game.player(p1).cards_in(HAND_ZONE).exactly::<1>(FOREST)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let card = rules::ArgRef::Arg(rules::Hooked::<OpeningHandAction>::CARD);
            let holder = rules::ArgRef::Arg(rules::Hooked::<OpeningHandAction>::PLAYER);
            let verdicts = |card_id| {
                let event = rules::Hooked {
                    hook: events::OpeningHandAction { card: card_id },
                    player: viewer,
                };
                cross_checks::assert_translation_matches::assert_old_translation_matches_new(
                    answers, &event, viewer, card, holder, 1,
                )
            };
            let violates = |verdicts: &[(frogmyr::Rel, Vec<Value>)],
                            entity: bevy::prelude::Entity| {
                verdicts.iter().any(|(relation, tuple)| {
                    *relation == datalog::Solver::VIOLATES
                        && tuple.get(1) == Some(&Value::Entity(entity.to_bits()))
                        && tuple.get(2) == Some(&Value::Entity(viewer.to_bits()))
                        && tuple.last()
                            == Some(&Value::Sym(opening_hand_action::NOT_IN_OPENING_HAND.card))
                })
            };
            let from_hand = verdicts(cards::CardId(*in_hand));
            assert!(
                !violates(&from_hand, *in_hand),
                "a card in its owner's opening hand may take its action"
            );
        })
        .unwrap();
        Ok(())
    }
}

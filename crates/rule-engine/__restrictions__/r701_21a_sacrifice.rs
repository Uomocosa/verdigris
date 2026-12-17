use crate::rules::prelude::*;

/// 701.21a To sacrifice a permanent, its controller moves it from the battlefield directly
/// to its owner's graveyard. A player can't sacrifice something that isn't a permanent, or
/// something that's a permanent they don't control. Sacrificing a permanent doesn't destroy
/// it, so regeneration or other effects that replace destruction can't affect this action.
///
/// # Notes
///
/// The `NOT_A_PERMANENT` restriction reads "can't sacrifice something that isn't a
/// permanent" (701.21a) as `has::<OnBattlefield>()`: a permanent controlled by another
/// player is not flagged. The gap is shared with the vocabulary copy of this restriction.
pub fn r701_21a_sacrifice() -> Vec<rules::Restriction> {
    vec![
        forbid(!Sacrifice::PERMANENT.is::<cards::OnBattlefield>())
            .citing(sacrifice::NOT_A_PERMANENT),
    ]
}

#[cfg(test)]
mod tests {
    use crate::datalog::assert_datalog::assert_datalog;
    use crate::datalog::relations::*;
    use bevy::prelude::Entity;
    use frogmyr::Value;
    use vocabulary::logic::event::Event;

    use crate::cross_checks;
    use crate::datalog;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::players;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r701_21a_sacrifice();
        assert_eq!(restrictions.len(), 1);
        assert_eq!(restrictions[0].id, sacrifice::NOT_A_PERMANENT);
        assert_eq!(
            restrictions[0].condition,
            !!Sacrifice::PERMANENT.is::<cards::OnBattlefield>()
        );
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Sacrifice::ID, X, Y, sacrifice::NOT_A_PERMANENT)
                <- candidate(Sacrifice::ID, X, Y), !has(X, on_battlefield),
                   !waived(Sacrifice::ID, X, Y, sacrifice::NOT_A_PERMANENT)
        ];
        assert_datalog!(r701_21a_sacrifice(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([GRIZZLY_BEARS]).hand([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.tick();
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let card = rules::ArgRef::Arg(Sacrifice::PERMANENT);
            let holder = rules::ArgRef::Arg(Sacrifice::CAUSE);
            let verdicts = |permanent| {
                let event = events::Sacrifice {
                    permanent,
                    cause: rules::EventId("608.2/resolve"),
                    player: viewer,
                    source: Entity::PLACEHOLDER,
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
                        && tuple.last() == Some(&Value::Sym(sacrifice::NOT_A_PERMANENT.card))
                })
            };
            assert!(
                !violates(&verdicts(*bears), *bears),
                "a permanent on the battlefield can be sacrificed"
            );
            assert!(
                violates(&verdicts(*in_hand), *in_hand),
                "a card in hand is not a permanent"
            );
        })
        .unwrap();
        Ok(())
    }
}

use crate::legality::prelude::*;

/// 508.1a The active player chooses which creatures that they control, if any, will attack.
/// The chosen creatures must be untapped, they can’t also be battles, and each one must either
/// have haste or have been controlled by the active player continuously since the turn began.
///
/// # See also
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its
/// activation cost can’t be activated unless the creature has been under its controller’s
/// control continuously since their most recent turn began. A creature can’t attack unless it
/// has been under its controller’s control continuously since their most recent turn began.
/// This rule is informally called the “summoning sickness” rule.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 508.1c The active player checks each creature they control to see whether it’s affected by
/// any restrictions (effects that say a creature can’t attack, or that it can’t attack unless
/// some condition is met). If any restrictions are being disobeyed, the declaration of
/// attackers is illegal.
///
/// # Notes
///
/// The `NOT_CONTROLLED` restriction reads “creatures that they control” (508.1a) as
/// `has::<OnBattlefield>()`: an attacker controlled by another player but on the battlefield
/// is not flagged. The `SUMMONING_SICK` restriction reads “each one must either have haste or
/// have been controlled … continuously since the turn began” (508.1a, 302.6, 702.10b) as an
/// unconditional `!has::<SummoningSick>()`: a creature with haste that is still summoning
/// sick is not exempted. Both gaps are shared with the vocabulary copy of these restrictions.
pub fn r508_1a_declare_attackers() -> Vec<rules::Restriction> {
    vec![
        forbid(!Attack::ATTACKER.is::<cards::Creature>()).citing(attack::NOT_A_CREATURE),
        forbid(!Attack::ATTACKER.is::<cards::OnBattlefield>()).citing(attack::NOT_CONTROLLED),
        forbid(Attack::ATTACKER.is::<cards::Tapped>()).citing(attack::TAPPED),
        forbid(Attack::ATTACKER.is::<cards::SummoningSick>()).citing(attack::SUMMONING_SICK),
    ]
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::legality_rules;
    use crate::mana;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TEST_BATTLE_FERVOR;
    use crate::testing::TestResult;
    use crate::testing::WALKING_CORPSE;

    use super::*;

    #[test]
    fn test_usage() {
        let restrictions = r508_1a_declare_attackers();
        assert_eq!(restrictions.len(), 4);
        assert_eq!(restrictions[0].id, attack::NOT_A_CREATURE);
        assert_eq!(
            restrictions[0].condition,
            !(!Attack::ATTACKER.is::<cards::Creature>())
        );
        assert_eq!(restrictions[1].id, attack::NOT_CONTROLLED);
        assert_eq!(restrictions[2].id, attack::TAPPED);
        assert_eq!(restrictions[3].id, attack::SUMMONING_SICK);
    }

    #[test]
    fn translation_matches_the_rule() {
        let datalog_rules = rules![
            violates(Attack::ID, C, P, attack::NOT_A_CREATURE)
                <- candidate(Attack::ID, C, P), !has(C, creature),
                   !waived(Attack::ID, C, P, attack::NOT_A_CREATURE);
            violates(Attack::ID, C, P, attack::NOT_CONTROLLED)
                <- candidate(Attack::ID, C, P), !has(C, on_battlefield),
                   !waived(Attack::ID, C, P, attack::NOT_CONTROLLED);
            violates(Attack::ID, C, P, attack::TAPPED)
                <- candidate(Attack::ID, C, P), has(C, tapped),
                   !waived(Attack::ID, C, P, attack::TAPPED);
            violates(Attack::ID, C, P, attack::SUMMONING_SICK)
                <- candidate(Attack::ID, C, P), has(C, summoning_sick),
                   !waived(Attack::ID, C, P, attack::SUMMONING_SICK)
        ];
        assert_datalog!(r508_1a_declare_attackers(), datalog_rules);
    }

    #[test]
    fn production_translation_agrees_with_the_new_path() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, FOREST, TEST_BATTLE_FERVOR])
                .battlefield_tapped([GRIZZLY_BEARS])
                .hand([GRIZZLY_BEARS, WALKING_CORPSE])
                .mana_pool(mana![1, B]),
            P2,
        ]);
        let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;
        game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
        let [first, second] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let tapped = if game.has::<cards::Tapped>(*first) {
            *first
        } else {
            *second
        };
        game.read_rules(|answers, _legal| {
            let viewer = players::PlayerId(*p1);
            let event = events::Attack {
                attacker: tapped,
                player: viewer,
            };
            let verdicts =
                legality_rules::assert_translation_matches::assert_new_translation_matches_old(
                    answers, &event, viewer, 4,
                );
            assert!(
                verdicts.iter().any(|(rel, tuple)| {
                    *rel == legality::DatalogLegality::VIOLATES
                        && tuple.last() == Some(&frogmyr::Value::from(attack::TAPPED))
                }),
                "a tapped creature cannot attack"
            );
        })
        .unwrap();
        Ok(())
    }
}

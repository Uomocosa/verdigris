use crate::BATTLEFIELD;
use crate::actions;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::keywords::landwalk;

#[test]
fn a_creature_with_swampwalk_cannot_be_blocked_while_the_defending_player_controls_a_swamp()
-> TestResult {
    const BOG_WRAITH: Card = Card::from_reference(magic_vocabulary::testing::BOG_WRAITH);
    const SWAMP: Card = Card::from_reference(magic_vocabulary::testing::SWAMP);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BOG_WRAITH, SWAMP]),
        P2.battlefield([GRIZZLY_BEARS, SWAMP]),
    ]);
    let [wraith] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BOG_WRAITH)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wraith]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority()])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: bears.into(),
        attacker: wraith.into(),
    }];

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(legal.blocks.contains(&(
        actions::BlockAssignment {
            blocker: bears.into(),
            attacker: wraith.into()
        },
        rules::Legality::Illegal(vec![rules::Why::Restriction(landwalk::BLOCKERS)])
    )));
    game.assert_legal_actions_agree()?;

    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(bears.into()),
                why: rules::Why::Restriction(landwalk::BLOCKERS),
            }],
        })
    );
    assert!(!game.is_blocking(bears));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BOG_WRAITH]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [wraith] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BOG_WRAITH)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wraith]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(bears, wraith)])])?;
    assert!(game.is_blocking(bears));
    game.assert_legal_actions_agree()?;
    Ok(())
}

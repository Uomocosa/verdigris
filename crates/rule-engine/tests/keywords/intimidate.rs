use crate::BATTLEFIELD;
use crate::actions;
use crate::keywords;
use crate::rules;
use crate::testing::*;
use crate::turns;
use magic_vocabulary::keywords::intimidate;

#[test]
fn a_creature_that_does_not_share_a_color_cannot_block_a_creature_with_intimidate() -> TestResult {
    const SPECTRAL_RIDER: Card = Card::from_reference(magic_vocabulary::testing::SPECTRAL_RIDER);
    const VAMPIRE_CUTTHROAT: Card =
        Card::from_reference(magic_vocabulary::testing::VAMPIRE_CUTTHROAT);
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SPECTRAL_RIDER]),
        P2.battlefield([GRIZZLY_BEARS, DARKSTEEL_MYR, WATCHWOLF]),
    ]);
    let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPECTRAL_RIDER)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [darksteel_myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
    let [watchwolf] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([rider]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority()])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: bears.into(),
        attacker: rider.into(),
    }];

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(legal.blocks.contains(&(
        actions::BlockAssignment {
            blocker: bears.into(),
            attacker: rider.into()
        },
        rules::Legality::Illegal(vec![rules::Why::Restriction(intimidate::BLOCKERS)])
    )));
    game.assert_legal_actions_agree()?;

    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(bears.into()),
                why: rules::Why::Restriction(intimidate::BLOCKERS),
            }],
        })
    );
    assert!(!game.is_blocking(bears));

    game.play([p2.declare_blockers([(darksteel_myr, rider), (watchwolf, rider)])])?;
    assert!(game.is_blocking(darksteel_myr));
    assert!(game.is_blocking(watchwolf));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([VAMPIRE_CUTTHROAT]),
        P2.battlefield([GRIZZLY_BEARS, TYPHOID_RATS, DARKSTEEL_MYR]),
    ]);
    let [cutthroat] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(VAMPIRE_CUTTHROAT)?;
    let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [rats] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
    let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([cutthroat]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority()])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: bears.into(),
        attacker: cutthroat.into(),
    }];

    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(bears.into()),
                why: rules::Why::Restriction(keywords::skulk::BLOCKERS),
            }],
        })
    );
    assert!(!game.is_blocking(bears));

    game.play([p2.declare_blockers([(rats, cutthroat), (myr, cutthroat)])])?;
    assert!(game.is_blocking(rats));
    assert!(game.is_blocking(myr));
    game.assert_legal_actions_agree()?;
    Ok(())
}

use crate::BATTLEFIELD;
use crate::actions;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn a_creature_with_defender_cannot_be_declared_as_an_attacker() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WALL_OF_STONE, MOGG_FLUNKIES, GRIZZLY_BEARS]),
        P2,
    ]);
    let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
    let [flunkies] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOGG_FLUNKIES)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
    ])?;

    game.act(p1, actions::Action::DeclareAttackers(vec![wall.into()]))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![wall.into()],
            why: vec![actions::DeclarationWhy {
                creature: Some(wall.into()),
                why: rules::Why::Restriction(keywords::defender::CANT_ATTACK),
            }],
        })
    );
    assert!(!game.is_attacking(wall));

    game.act(p1, actions::Action::DeclareAttackers(vec![flunkies.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotAttack {
            attackers: vec![flunkies.into()],
            why: vec![actions::DeclarationWhy {
                creature: None,
                why: rules::Why::Restriction(
                    MOGG_FLUNKIES.restriction::<events::DeclareAttackers>().unwrap(),
                ),
            }],
        })
    );
    assert!(!game.is_attacking(flunkies));

    game.play([p1.declare_attackers([flunkies, bears])])?;
    assert!(game.is_attacking(flunkies));
    assert!(game.is_attacking(bears));
    Ok(())
}

#[test]
fn a_static_defender_loss_allows_attacking() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WALL_OF_STONE]),
        P2.battlefield([TEST_WALL_OF_DREAD]),
    ]);
    let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALL_OF_STONE)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wall]),
    ])?;

    assert!(game.is_attacking(wall));
    Ok(())
}

#[test]
fn a_creature_that_waives_defender_can_attack() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TEST_EAGER_WALL]), P2]);
    let [wall] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_EAGER_WALL)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([wall]),
    ])?;

    assert!(game.is_attacking(wall));
    Ok(())
}

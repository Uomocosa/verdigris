use crate::actions;
use crate::keywords;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, HAND};

#[test]
fn unleash_creature_cant_block_while_it_has_a_plus_one_counter() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([BATTLEGROWTH]).mana_pool(mana![G]),
        P2.battlefield([GORE_HOUSE_CHAINWALKER]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [chainwalker] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GORE_HOUSE_CHAINWALKER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([
        p1.pass_priority(),
        p2.declare_blockers([(chainwalker, bears)]),
    ])?;
    assert!(game.is_blocking(chainwalker));

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([BATTLEGROWTH]).mana_pool(mana![G]),
        P2.battlefield([GORE_HOUSE_CHAINWALKER]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [chainwalker] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GORE_HOUSE_CHAINWALKER)?;
    let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(BATTLEGROWTH)?;
    game.play([
        p1.cast(growth).targeting(chainwalker).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority()])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: chainwalker.into(),
        attacker: bears.into(),
    }];
    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(chainwalker.into()),
                why: rules::Why::Restriction(keywords::unleash::CANT_BLOCK),
            }],
        })
    );
    assert!(!game.is_blocking(chainwalker));
    Ok(())
}

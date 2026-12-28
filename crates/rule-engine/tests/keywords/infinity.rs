use crate::BATTLEFIELD;
use crate::HARNESSED;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;

#[test]
fn infinity_ability_does_not_trigger_while_not_harnessed() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([THE_MIND_STONE, GRIZZLY_BEARS]), P2]);
    let [mind_stone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THE_MIND_STONE)?;
    let [grizzly_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
    assert!(
        !game.get::<cards::Designations>(mind_stone).is_some_and(|held| held.contains(HARNESSED)),
        "701.64b: not harnessed"
    );
    assert_eq!(
        game.trigger_sources().len(),
        0,
        "702.186b: no infinity ability"
    );
    assert!(
        game.card(grizzly_bears).is_in(BATTLEFIELD).of(p1),
        "702.186b: nothing was exiled and returned"
    );
    Ok(())
}

#[test]
fn infinity_ability_triggers_while_harnessed() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([THE_MIND_STONE, GRIZZLY_BEARS]).mana_pool(mana![5, W]),
        P2,
    ]);
    let [mind_stone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THE_MIND_STONE)?;
    let [grizzly_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    game.play([
        p1.activate_ability(mind_stone.activated_ability()).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(game.last_rejection().is_none());
    assert!(
        game.get::<cards::Designations>(mind_stone).is_some_and(|held| held.contains(HARNESSED)),
        "701.64a: harness makes the permanent harnessed"
    );
    for _ in 0..200 {
        if game.target_choice().is_some() {
            break;
        }
        game.pass_priority()?;
    }
    assert!(
        game.trigger_sources().contains(&mind_stone.into()),
        "702.186b: the harnessed permanent's infinity ability triggers at your end step"
    );
    assert_eq!(
        game.target_choice(),
        Some(pick(1).from([*grizzly_bears])),
        "702.186b: another nonland permanent you control is the only legal target"
    );
    game.play([TestPlayerActions::of(p1).targeting(grizzly_bears)])?;
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    let [returned_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert!(game.card(returned_bears).is_in(BATTLEFIELD).of(p1));
    assert!(
        *returned_bears != *grizzly_bears,
        "702.186b: the target was exiled and returned as a new object"
    );
    Ok(())
}

use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn frogmite_costs_two_less_for_two_artifacts() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![2]),
        P2,
    ]);
    let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
    game.play([p1.cast(frogmite)])?;
    assert!(game.stack().has(FROGMITE));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![1]),
        P2,
    ]);
    let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
    let err = game.play([p1.cast(frogmite)]).unwrap_err();
    let [frogmite_back] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: frogmite_back.into()
        })
    );
    assert_eq!(game.mana_pool(p1), mana![1]);
    Ok(())
}
#[test]
fn frogmite_gains_a_second_affinity_from_mycosynth_golem() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([MYCOSYNTH_GOLEM, ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]),
        P2,
    ]);
    let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
    game.play([p1.cast(frogmite)])?;
    assert!(game.stack().has(FROGMITE));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}

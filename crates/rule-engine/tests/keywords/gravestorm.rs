use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};

#[test]
fn gravestorm_copies_ominous_harvest_for_each_permanent_put_into_a_graveyard_this_turn()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([
            MURDER,
            MURDER,
            MURDER,
            OMINOUS_HARVEST,
            EXPLOSIVE_DERAILMENT,
        ])
        .mana_pool(mana![1, B, B, 1, B, B, 2, B, 1, B, B, 4, R]),
        P2.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            DECAYED_ZOMBIE_TOKEN,
            BONESPLITTER,
        ]),
    ]);
    let [murder_one, murder_two, murder_three] =
        game.player(p1).cards_in(HAND).exactly::<3>(MURDER)?;
    let [harvest] = game.player(p1).cards_in(HAND).exactly::<1>(OMINOUS_HARVEST)?;
    let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
    let [bears_one, bears_two, bears_three] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(GRIZZLY_BEARS)?;
    let [decayed_zombie] =
        game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
    let [bonesplitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;

    game.play([
        p1.cast(murder_one).targeting(bears_one).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.cast(murder_two).targeting(bears_two).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 2);

    game.play([p1.cast(derailment).choose_modes(&[0, 1])])?;
    game.play([
        TestPlayerActions::of(p1).targeting(decayed_zombie).targeting(bonesplitter).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(game.moved(bonesplitter).to(GRAVEYARD).of(p2));
    assert_eq!(
        game.player(p2).cards_in(BATTLEFIELD).count(),
        1,
        "the token is gone too"
    );

    game.play([p1.cast(harvest).targeting(p2)])?;
    game.play([
        p1.cast(murder_three).targeting(bears_three).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 4);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([
        p1.decline(),
        p1.decline(),
        p1.decline(),
        p1.decline(),
        p1.decline(),
    ])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    assert_eq!(game.life(p2), 14);
    assert_eq!(game.player(p2).cards_in(HAND).count(), 6);
    Ok(())
}

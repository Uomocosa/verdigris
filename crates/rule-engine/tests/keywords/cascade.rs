use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn cascaded_x_spell_with_untapped_mana_gets_x_zero_without_asking() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([LET_THE_GALAXY_BURN])
            .battlefield([MOUNTAIN])
            .mana_pool(mana![8, R])
            .library([LET_THE_GALAXY_BURN]),
        P2,
    ]);
    let [burn] = game.player(p1).cards_in(HAND).exactly::<1>(LET_THE_GALAXY_BURN)?;

    game.play([
        p1.cast(burn).choose_number(3).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    game.play([p1.accept()])?;
    assert!(
        game.pending_choice().is_none(),
        "107.3b: the cascaded spell is cast without paying its mana cost, so X is 0 and not asked"
    );
    let [_original, _copy] = game.stack().exactly::<2>(LET_THE_GALAXY_BURN)?;
    Ok(())
}

use crate::BATTLEFIELD;
use crate::EXILE;
use crate::HAND;
use crate::LIBRARY;
use crate::actions;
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

#[test]
fn cascading_into_burst_lightning_offers_the_kicker_cost_and_the_kicked_spell_deals_four()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([BLOODBRAID_ELF])
            .mana_pool(mana![6, R, G])
            .library([BURST_LIGHTNING, GRIZZLY_BEARS]),
        P2,
    ]);
    let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

    game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.play([p1.accept()])?;
    assert!(
        game.pending_choice().is_some(),
        "118.9d: the kicker additional cost is offered for the free cast (601.2b)"
    );
    game.play([p1.accept()])?;
    assert!(
        game.pending_choice().is_some(),
        "601.2c: the kicked spell's target is asked after the kicker answer"
    );
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
    game.tick();
    assert!(
        game.stack().has(BURST_LIGHTNING),
        "the cascaded spell is on the stack"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "118.9d: the {{4}} kicker is paid on top of the free cast"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p2),
        16,
        "702.33d: kicked, Burst Lightning deals 4"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(game.player(p1).cards_in(BATTLEFIELD).has(BLOODBRAID_ELF));
    Ok(())
}

#[test]
fn cascading_spell_with_x_compares_its_mana_value_with_the_chosen_x() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([LET_THE_GALAXY_BURN]).mana_pool(mana![8, R]).library([
            MOUNTAIN,
            FOREST,
            ENDLESS_SWARM,
            GRIZZLY_BEARS,
        ]),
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
        game.stack().has(ENDLESS_SWARM),
        "202.3e: X is 3 on the stack, so the spell's mana value is 9 and Endless Swarm's 8 is less"
    );
    assert!(!game.stack().has(GRIZZLY_BEARS));
    Ok(())
}

#[test]
fn cascading_into_lightning_bolt_under_thalia_charges_the_increase_on_the_free_cast() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([BLOODBRAID_ELF])
            .mana_pool(mana![2, R, G])
            .library([LIGHTNING_BOLT, GRIZZLY_BEARS]),
        P2.battlefield([THALIA_GUARDIAN_OF_THRABEN]),
    ]);
    let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

    game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.play([p1.accept()])?;
    game.act(p1, actions::Action::Choose(vec![p2.into()]))?;

    assert_eq!(game.life(p2), 20, "118.9d: the bolt was not cast for free");
    assert!(!game.stack().has(LIGHTNING_BOLT));
    assert!(
        game.last_rejection().is_some(),
        "118.9d/732.1: the unpayable increased cost returns the cast"
    );
    game.tick();
    game.tick();
    assert!(
        game.player(p1).cards_in(LIBRARY).has(LIGHTNING_BOLT),
        "702.85a/732.1: a cast that was returned wasn't cast, so the bolt is put on the bottom with the rest"
    );
    Ok(())
}

#[test]
fn cascade_with_no_matching_card_puts_all_exiled_cards_on_the_bottom() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([BLOODBRAID_ELF]).mana_pool(mana![2, R, G]).library([MOUNTAIN, FOREST]),
        P2,
    ]);
    let [elf] = game.player(p1).cards_in(HAND).exactly::<1>(BLOODBRAID_ELF)?;

    game.play([p1.cast(elf).pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();
    assert!(
        game.pending_choice().is_none(),
        "702.85a: no nonland card with a smaller mana value turned up, so no cast is offered"
    );
    assert!(game.stack().has(BLOODBRAID_ELF));
    assert!(
        game.player(p1).cards_in(LIBRARY).has(MOUNTAIN),
        "702.85a: all cards exiled this way that weren't cast go on the bottom"
    );
    assert!(game.player(p1).cards_in(LIBRARY).has(FOREST));
    assert_eq!(game.player(p1).cards_in(EXILE).count(), 0);
    Ok(())
}

#[test]
#[ignore = "known bug: cascade compares with Let the Galaxy Burn's mana value after it left the stack (X counts 0), so it casts Grizzly Bears instead of Endless Swarm; expected: 608.2h (the object's last known information, here mana value 9 with X 3); fix: read the last known mana value of the cascading spell"]
fn cascade_after_its_x_spell_was_countered() -> TestResult {
    use crate::HAND;
    let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
        P1.hand([LET_THE_GALAXY_BURN]).mana_pool(mana![8, R]).library([
            MOUNTAIN,
            FOREST,
            ENDLESS_SWARM,
            GRIZZLY_BEARS,
        ]),
        P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
    ]);
    let [burn] = game.player(p1).cards_in(HAND).exactly::<1>(LET_THE_GALAXY_BURN)?;
    let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
    game.play([p1.cast(burn).choose_number(3).pass_priority()])?;
    let [on_stack] = game.stack().exactly::<1>(LET_THE_GALAXY_BURN)?;
    game.play([
        p2.cast(cancel).targeting(on_stack).pass_priority(),
        p1.pass_priority(),
    ])?;
    game.tick();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.play([p1.accept()])?;
    assert!(
        game.stack().has(ENDLESS_SWARM),
        "608.2h: the last known mana value is 9"
    );
    Ok(())
}

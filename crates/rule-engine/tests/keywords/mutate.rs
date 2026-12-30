use crate::GRAVEYARD;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn gemrazer_cast_for_mutate_merges_on_top_of_the_target_creature() -> TestResult {
    let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
        P2,
    ]);
    let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.cast_in_form(gemrazer, mutate).targeting(bears)])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.140a: the mutate cost was paid, not the printed mana cost"
    );
    let [gemrazer_on_stack] = game.stack().exactly::<1>(GEMRAZER)?;

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.choose([gemrazer_on_stack])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(
        game.player(p1).cards_in(BATTLEFIELD).count(),
        1,
        "702.140c/729.3: one merged permanent, not two permanents"
    );
    let [merged] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert_eq!(
        game.pt(merged),
        Some(crate::pt!(4, 4)),
        "702.140e: its other characteristics are derived from the topmost card or token"
    );
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*merged, false);
        assert_eq!(
            &*permanent.name, "Gemrazer",
            "729.2a: a merged permanent has only the characteristics of its topmost component"
        );
    })
    .unwrap();
    Ok(())
}

#[test]
fn gemrazer_with_an_illegal_mutate_target_enters_as_a_creature() -> TestResult {
    let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([
        p1.cast_in_form(gemrazer, mutate).targeting(bears).pass_priority(),
        p2.cast(bolt).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let [gemrazer_on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GEMRAZER)?;
    assert_eq!(
        game.pt(gemrazer_on_battlefield),
        Some(crate::pt!(4, 4)),
        "702.140b: it ceases to be a mutating creature spell and continues resolving as a creature spell"
    );
    assert!(
        game.get::<cards::MergedComponents>(gemrazer_on_battlefield).is_none(),
        "702.140b: it does not merge, so it is not a merged permanent"
    );
    Ok(())
}

#[test]
fn gemrazer_cast_normally_is_a_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([GEMRAZER]).mana_pool(mana![3, G]), P2]);
    let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;

    game.play([
        p1.cast(gemrazer).decline().pass_priority(),
        p2.pass_priority(),
    ])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GEMRAZER)?;
    assert!(
        game.get::<cards::MergedComponents>(entered).is_none(),
        "702.140a: a normal cast is not a mutating creature spell"
    );
    assert_eq!(game.pt(entered), Some(crate::pt!(4, 4)));
    Ok(())
}

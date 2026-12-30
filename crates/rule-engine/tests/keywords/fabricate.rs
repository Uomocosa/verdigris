use crate::cards;
use crate::counters;
use crate::mana;
use crate::pt;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND, PLUS_ONE_PLUS_ONE};

const SERVO_TOKEN: Card = Card {
    name: TestCardName("Servo Token"),
    definition: || {
        magic_vocabulary::card_text::cards::token([])
            .artifact()
            .creature(pt!(1, 1))
            .subtype(magic_vocabulary::SERVO)
    },
};

#[test]
fn fabricate_puts_a_counter_instead_of_a_servo_when_accepted() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]), P2]);
    let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 1);
    Ok(())
}

#[test]
fn fabricate_creates_a_servo_instead_of_a_counter_when_declined() -> TestResult {
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]), P2]);
    let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    assert_eq!(game.get::<counters::Counters>(entered), None);
    let [servo] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SERVO_TOKEN)?;
    assert!(game.has::<cards::Token>(servo));
    assert_eq!(game.pt(servo), Some(crate::pt!(1, 1)));
    Ok(())
}

#[test]
fn fabricate_creates_a_servo_when_the_permanent_left_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([GLINT_SLEEVE_ARTISAN]).mana_pool(mana![2, W]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [artisan] = game.player(p1).cards_in(HAND).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p1.cast(artisan).pass_priority(), p2.pass_priority()])?;
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLINT_SLEEVE_ARTISAN)?;
    game.play([p1.pass_priority()])?;
    game.play([
        p2.cast(bolt).targeting(entered).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(entered).to(GRAVEYARD).of(p1));
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.pending_choice().is_none());
    assert_eq!(game.get::<counters::Counters>(entered), None);
    let [servo] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SERVO_TOKEN)?;
    assert_eq!(game.pt(servo), Some(crate::pt!(1, 1)));
    Ok(())
}

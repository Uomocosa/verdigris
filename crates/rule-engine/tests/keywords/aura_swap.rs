use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::pt;
use crate::testing::*;
use magic_vocabulary::terms;

#[test]
fn aura_swap_player_picks_one_of_two_aura_cards_in_hand() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ARCANUM_WINGS, HOLY_STRENGTH, HYENA_UMBRA])
            .battlefield([GRIZZLY_BEARS])
            .mana_pool(mana![1, U, 2, U]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
    let [hyena] = game.player(p1).cards_in(HAND).exactly::<1>(HYENA_UMBRA)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(wings).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

    game.play([
        p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.act(p1, actions::Action::Choose(vec![*hyena]))?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(game.mana_pool(p1), mana![]);
    let [hyena_on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HYENA_UMBRA)?;
    assert_eq!(
        game.get::<cards::Enchanting>(hyena_on_battlefield),
        Some(cards::Enchanting(*bears))
    );
    assert!(game.player(p1).cards_in(HAND).has(ARCANUM_WINGS));
    assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
    assert_eq!(game.pt(bears), Some(pt!(3, 3)));
    assert!(
        game.did_rows::<crate::events::Exchange>().iter().any(|row| {
            row.arg == *crate::events::Exchange::CAUSE
                && row.value
                    == frogmyr::Value::from(magic_vocabulary::terms::EventId("702.65a/aura-swap"))
        }),
        "the resolving aura swap ability writes its keyword id as the exchange's cause"
    );
    Ok(())
}

#[test]
fn aura_swap_does_nothing_when_the_player_declines() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ARCANUM_WINGS, HOLY_STRENGTH])
            .battlefield([GRIZZLY_BEARS])
            .mana_pool(mana![1, U, 2, U]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(wings).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

    game.play([
        p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.decline()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*bears))
    );
    assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
    assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
    assert_eq!(game.pt(bears), Some(pt!(2, 2)));
    Ok(())
}

#[test]
fn aura_swap_without_an_aura_card_in_hand_does_nothing() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ARCANUM_WINGS, GRIZZLY_BEARS])
            .battlefield([GRIZZLY_BEARS])
            .mana_pool(mana![1, U, 2, U]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(wings).targeting(bears).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

    game.play([
        p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.last_rejection().is_none());
    assert_eq!(game.mana_pool(p1), mana![]);
    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*bears))
    );
    assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.pt(bears), Some(pt!(2, 2)));
    Ok(())
}

#[test]
fn aura_swap_cannot_exchange_with_an_aura_that_cannot_enchant_that_permanent() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([ARCANUM_WINGS, DEAD_WEIGHT]).mana_pool(mana![1, U, B, 2, U]),
        P2.battlefield([WHITE_KNIGHT]),
    ]);
    let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
    let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;

    game.play([
        p1.cast(wings).targeting(knight).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*knight))
    );

    game.play([
        p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*knight))
    );
    assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
    assert!(game.player(p1).cards_in(HAND).has(DEAD_WEIGHT));
    assert_eq!(game.pt(knight), Some(pt!(2, 2)));
    Ok(())
}

#[test]
fn aura_swap_cannot_exchange_an_aura_its_controller_does_not_own() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS])
            .battlefield_owned_by(&P2, [ARCANUM_WINGS])
            .attached(ARCANUM_WINGS, GRIZZLY_BEARS)
            .hand([HOLY_STRENGTH])
            .mana_pool(mana![2, U]),
        P2,
    ]);
    let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*bears)),
        "702.65a: the Aura is attached, so only its ownership can refuse the exchange"
    );

    game.play([
        p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.accept()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
    assert_eq!(
        game.get::<cards::Enchanting>(wings),
        Some(cards::Enchanting(*bears)),
        "701.12d: cards in different zones exchange only if all are owned by the same player"
    );
    assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
    Ok(())
}

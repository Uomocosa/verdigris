use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::LIBRARY;
use crate::cards;
use crate::cost;
use crate::mana;
use crate::testing::*;

#[test]
fn splicing_glacial_ray_onto_reach_through_mists_draws_and_deals_two_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([REACH_THROUGH_MISTS, GLACIAL_RAY]).mana_pool(mana![1, U, R]),
        P2,
    ]);
    let [reach] = game.player(p1).cards_in(HAND).exactly::<1>(REACH_THROUGH_MISTS)?;
    let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
    game.play([
        p1.cast(reach).choose([ray]).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(
        game.life(p2),
        18,
        "702.47a/c: the spliced text deals 2 damage"
    );
    assert_eq!(
        game.player(p1).cards_in(LIBRARY).count(),
        11,
        "702.47c: the main spell still draws"
    );
    assert!(
        game.card(ray).is_in(HAND).of(p1),
        "702.47a: the spliced card stays in hand"
    );
    assert!(game.moved(reach).to(GRAVEYARD).of(p1));
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.47a: the splice cost is paid as an additional cost"
    );
    Ok(())
}
#[test]
fn casting_reach_through_mists_without_splicing_only_draws() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([REACH_THROUGH_MISTS, GLACIAL_RAY]).mana_pool(mana![1, U, R]),
        P2,
    ]);
    let [reach] = game.player(p1).cards_in(HAND).exactly::<1>(REACH_THROUGH_MISTS)?;
    let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
    game.play([
        p1.cast(reach).choose([]).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(game.life(p2), 20);
    assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 11);
    assert!(game.card(ray).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, R]);
    Ok(())
}
#[test]
fn glacial_ray_cannot_be_spliced_onto_a_non_arcane_spell() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([LIGHTNING_BOLT, GLACIAL_RAY]).mana_pool(mana![1, R, R]),
        P2,
    ]);
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
    game.play([
        p1.cast(bolt).targeting(p2).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert_eq!(
        game.life(p2),
        17,
        "702.47a: splice onto Arcane only, so the bolt is unchanged"
    );
    assert!(game.card(ray).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, R]);
    Ok(())
}
const ARCANE_AWAKEN: Card = Card {
    name: TestCardName("Arcane Awaken"),
    definition: || {
        cards::instant("Arcane Awaken", cost![U])
            .subtype(magic_vocabulary::prelude::ARCANE)
            .spell(magic_vocabulary::card_text::draw(1))
            .keyword(magic_vocabulary::keywords::awaken(4, cost![1, U]))
    },
};
#[test]
fn splicing_glacial_ray_onto_an_awaken_spell_still_asks_the_awaken_target() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FOREST]).hand([ARCANE_AWAKEN, GLACIAL_RAY]).mana_pool(mana![2, U, R]),
        P2,
    ]);
    let [arcane] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANE_AWAKEN)?;
    let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    game.play([p1.cast(arcane)])?;
    let mut asked_ray_target = false;
    for _ in 0..8 {
        for _ in 0..12 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        let Some(choice) = game.pending_choice().map(|choice| format!("{choice:?}")) else {
            break;
        };
        if choice.contains(&format!("{:?}", *ray)) {
            game.play([p1.choose([ray])])?;
        } else if choice.contains("601.2c") && !asked_ray_target {
            asked_ray_target = true;
            game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        } else if choice.contains("601.2c") {
            game.play([TestPlayerActions::of(p1).targeting(forest)])?;
        } else {
            game.play([p1.accept()])?;
        }
    }
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    for _ in 0..12 {
        game.tick();
    }
    assert_eq!(
        game.life(p2),
        18,
        "702.47a/c: the spliced text deals 2 damage"
    );
    assert_eq!(
        game.pt(forest),
        Some(crate::pt!(4, 4)),
        "702.113a: the awaken target land becomes a 0/0 Elemental with four counters"
    );
    Ok(())
}

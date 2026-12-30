use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;

#[test]
fn fused_cast_pays_both_halves_and_resolves_left_then_right() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([ALIVE_WELL]).mana_pool(mana![3, G, W]),
        P2,
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
    game.play([p1.cast_in_form(card, magic_vocabulary::terms::CastForm::Fused)])?;
    let [on_stack] = game.stack().exactly::<1>(ALIVE_WELL)?;
    game.read_rules(|answers, _legal| {
        assert_eq!(
            answers.rules.announced_form(*on_stack),
            magic_vocabulary::terms::CastForm::Fused
        );
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(spell.mana_value, 5, "702.102b/709.4d: both halves combined");
        assert_eq!(
            spell.colors,
            vec![cards::Color::White, cards::Color::Green],
            "702.102c: the total cost includes each half"
        );
    })
    .unwrap();
    assert_eq!(game.mana_pool(p1), mana![], "both halves’ costs were paid");
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [centaur] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CENTAUR_TOKEN)?;
    assert_eq!(game.pt(centaur), Some(crate::pt!(3, 3)), "Alive resolved");
    assert_eq!(
        game.life(p1),
        24,
        "702.102d: Well resolves after Alive, so it counts the Bear and the new Centaur"
    );
    game.assert_legal_actions_agree()?;
    Ok(())
}
#[test]
fn fused_left_then_right_counts_the_new_centaur() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([ALIVE_WELL]).mana_pool(mana![3, G, W]),
        P2,
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
    game.play([p1.cast_in_form(card, magic_vocabulary::terms::CastForm::Fused)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p1),
        24,
        "702.102d: left first (the Centaur exists), then Well counts it: 2 x 2 creatures"
    );
    Ok(())
}
#[test]
fn a_split_card_cannot_be_cast_fused_from_the_graveyard() -> TestResult {
    let (mut game, [p1, ..]) =
        MockGame::new([P1.graveyard([ALIVE_WELL]).mana_pool(mana![3, G, W]), P2]);
    let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALIVE_WELL)?;
    game.act(
        p1,
        actions::Action::from_cast_in_form(card.into(), magic_vocabulary::terms::CastForm::Fused),
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotCast { spell: card.into() }),
        "702.102a: fuse applies while the card is in a player’s hand"
    );
    assert!(game.card(card).is_in(GRAVEYARD).of(p1));
    game.assert_legal_actions_agree()?;
    Ok(())
}
#[test]
fn fused_wear_tear_asks_a_target_for_each_half_and_destroys_both() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
        P2.battlefield([PERILOUS_MYR, RULE_OF_LAW]),
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
    let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
    let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
    game.play([
        p1.cast_in_form(card, magic_vocabulary::terms::CastForm::Fused)
            .targeting(myr)
            .targeting(rule)
            .pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(
        game.moved(myr).to(GRAVEYARD).of(p2),
        "Wear destroyed the artifact"
    );
    assert!(
        game.moved(rule).to(GRAVEYARD).of(p2),
        "Tear destroyed the enchantment"
    );
    assert!(game.moved(card).to(GRAVEYARD).of(p1));
    Ok(())
}
#[test]
fn fused_wear_tear_still_destroys_the_enchantment_when_the_artifact_is_gone() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
        P2.battlefield([PERILOUS_MYR, RULE_OF_LAW]).hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
    let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
    let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p1.cast_in_form(card, magic_vocabulary::terms::CastForm::Fused)
            .targeting(myr)
            .targeting(rule),
        p1.pass_priority(),
        p2.cast(murder).targeting(myr).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(myr).to(GRAVEYARD).of(p2));
    assert!(
        game.stack().has(WEAR_TEAR),
        "the fused spell is still on the stack"
    );
    game.pass_priority_all()?;
    game.pass_priority_all()?;
    assert!(
        game.moved(rule).to(GRAVEYARD).of(p2),
        "608.2b: one illegal target does not stop the other half"
    );
    assert!(game.moved(card).to(GRAVEYARD).of(p1));
    Ok(())
}
#[test]
fn fused_wear_tear_without_an_enchantment_to_target_cannot_be_cast() -> TestResult {
    let (mut game, [p1, ..]) = MockGame::new([
        P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
        P2.battlefield([PERILOUS_MYR]),
    ]);
    let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.iter().any(|(action, legality)| *action
            == actions::Action::from_cast_in_form(
                card.into(),
                magic_vocabulary::terms::CastForm::Fused
            )
            && matches!(legality, crate::rules::Legality::Illegal(_))),
        "601.2c/702.102: a fused spell needs a legal target for each half, so it is not listed as castable"
    );
    let err =
        game.play([p1.cast_in_form(card, magic_vocabulary::terms::CastForm::Fused)]).unwrap_err();
    let [card_back] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::NoLegalTargets {
            spell: card_back.into()
        })
    );
    assert!(game.moved(card).to(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, R, W]);
    Ok(())
}

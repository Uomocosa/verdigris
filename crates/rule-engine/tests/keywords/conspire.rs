use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD};

#[test]
fn conspire_taps_two_creatures_sharing_a_color_and_copies_with_a_new_target() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS])
            .hand([GLEEFUL_SABOTAGE, GRIZZLY_BEARS])
            .mana_pool(mana![1, G, 1, G]),
        P2.battlefield([CAPRICHROME, ENCHANTRESS_PRESENCE]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [bear_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
    let [bear_on_battlefield] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    let [enchantment] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ENCHANTRESS_PRESENCE)?;
    game.play([p1.cast(bear_in_hand).pass_priority(), p2.pass_priority()])?;
    let _ = bear_on_battlefield;
    let [bear_one, bear_two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    let bears = [bear_one, bear_two];
    let sick_bears = bears.iter().filter(|card| game.has::<cards::SummoningSick>(**card)).count();
    assert_eq!(
        sick_bears, 1,
        "302.6: the creature cast this turn is summoning sick"
    );
    game.play([p1.cast(gleeful).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
    game.play([p1.tap(bears)])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.78a: conspire taps two creatures"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.78a: no harmonize-style generic reduction for a tapped creature"
    );
    for bear in &bears {
        assert!(
            game.is_tapped(*bear),
            "702.78a: each creature tapped for conspire"
        );
    }
    assert_eq!(
        bears.iter().filter(|card| game.has::<cards::SummoningSick>(**card)).count(),
        1,
        "302.6: the creature tapped for conspire is still summoning sick"
    );
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(enchantment)])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(
        game.moved(artifact).to(GRAVEYARD).of(p2),
        "702.78a: the original spell destroys its target"
    );
    assert!(
        game.moved(enchantment).to(GRAVEYARD).of(p2),
        "707.10c: the copy destroys its new target"
    );
    assert!(game.moved(gleeful).to(GRAVEYARD).of(p1));
    Ok(())
}

#[test]
fn multiple_instances_of_conspire_each_pay_separately() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand([GARY_CONSPIRATOR])
            .mana_pool(mana![1, G]),
        P2,
    ]);
    let [conspirator] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CONSPIRATOR)?;
    let [bear_one, bear_two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([p1.cast(conspirator).decline()])?;
    game.play([p1.accept()])?;
    game.play([p1.tap([bear_one, bear_two])])?;
    assert_eq!(game.last_rejection(), None, "702.78b: second conspire paid");
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    let [_one, _two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
    Ok(())
}

#[test]
fn conspire_cannot_be_paid_twice_with_the_same_creature() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand([GLEEFUL_SABOTAGE])
            .mana_pool(mana![1, G]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [bear_one, bear_two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    game.play([p1.cast(gleeful).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
    game.play([p1.tap([bear_one])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.78a: the first creature is tapped"
    );
    game.tick();
    game.tick();
    game.act(p1, actions::Action::Choose(vec![bear_one.into()]))?;
    assert!(
        game.last_rejection().is_some(),
        "702.78a: the same creature cannot be tapped twice for one conspire payment: {:?}",
        game.last_rejection()
    );
    game.play([p1.tap([bear_two])])?;
    assert!(game.is_tapped(bear_one));
    assert!(game.is_tapped(bear_two));
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn conspire_with_one_creature_sharing_a_color_cannot_be_paid() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GOBLIN_ARSONIST])
            .hand([GLEEFUL_SABOTAGE])
            .mana_pool(mana![1, G]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [arsonist] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_ARSONIST)?;
    let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
    let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: gleeful_back.into()
        }),
        "601.2h: an unpayable conspire cost returns the spell to before the cast"
    );
    assert!(game.card(gleeful_back).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![1, G]);
    assert!(!game.is_tapped(bears));
    assert!(!game.is_tapped(arsonist));
    Ok(())
}

#[test]
fn a_phased_out_creature_cannot_be_picked_for_conspire() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
            .hand([GLEEFUL_SABOTAGE, REALITY_RIPPLE])
            .mana_pool(mana![1, G, 1, U]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
    let [bear_one, bear_two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
    game.play([
        p1.cast(ripple).targeting(bear_one).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.tick();
    assert!(
        game.has::<cards::PhasedOut>(bear_one),
        "702.26b: the first Bear is phased out"
    );
    let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
    let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: gleeful_back.into()
        }),
        "702.26b: a phased-out creature cannot be picked for conspire, so only one legal creature remains"
    );
    assert!(game.card(gleeful_back).is_in(HAND).of(p1));
    assert!(!game.is_tapped(bear_one));
    assert!(!game.is_tapped(bear_two));
    Ok(())
}

#[test]
fn a_creature_tapped_for_conspire_gives_no_mana_for_the_same_spell() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, GRIZZLY_BEARS, FOREST])
            .hand([GLEEFUL_SABOTAGE])
            .mana_pool(mana![1]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
    let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    game.play([p1.cast(gleeful).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
    game.play([p1.tap([elves, bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "702.78a: both creatures chosen"
    );
    assert!(
        game.is_tapped(elves),
        "702.78a: a creature is tapped when picked for the cost, before the 601.2g mana window"
    );
    game.act(
        p1,
        actions::Action::ActivateManaAbility {
            source: elves.into(),
            produces: cards::ManaType::from(cards::Color::Green),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateManaAbility {
            permanent: elves.into()
        }),
        "601.2g: a creature tapped for conspire gives no mana for this spell"
    );
    assert_eq!(game.mana_pool(p1), mana![1]);
    game.play([p1.activate_ability(forest.ability())])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "the Forest's mana pays the green mana"
    );
    assert!(game.is_tapped(bears));
    assert!(game.stack().has(GLEEFUL_SABOTAGE));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    for _ in 0..8 {
        game.pass_priority_all()?;
    }
    game.tick();
    game.tick();
    assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn conspire_creature_is_untapped_when_the_cast_is_returned_for_want_of_mana() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([LLANOWAR_ELVES, GRIZZLY_BEARS])
            .hand([GLEEFUL_SABOTAGE])
            .mana_pool(mana![1]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    game.play([p1.cast(gleeful).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
    let err = game.play([p1.tap([elves, bears])]).unwrap_err();
    let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: gleeful_back.into()
        }),
        "601.2h: with no untapped mana source left the cast is returned"
    );
    assert!(
        !game.is_tapped(elves),
        "732.1: the creature tapped for the cost is untapped again"
    );
    assert!(
        !game.is_tapped(bears),
        "732.1: the creature tapped for the cost is untapped again"
    );
    assert_eq!(game.mana_pool(p1), mana![1]);
    Ok(())
}

#[test]
fn conspire_multicoloured_creature_shares_a_colour_with_the_spell() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WATCHWOLF, GRIZZLY_BEARS]).hand([GLEEFUL_SABOTAGE]).mana_pool(mana![1, G]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    game.play([p1.cast(gleeful).accept()])?;
    game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
    game.play([p1.tap([wolf, bears])])?;
    assert_eq!(
        game.last_rejection(),
        None,
        "105.2b: the green/white Watchwolf shares green with Gleeful Sabotage"
    );
    assert!(game.is_tapped(wolf));
    assert!(game.is_tapped(bears));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.decline()])?;
    for _ in 0..6 {
        game.pass_priority_all()?;
    }
    game.tick();
    assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
    Ok(())
}

#[test]
fn conspire_colourless_creature_shares_no_colour_with_the_spell() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([WATCHWOLF, ORNITHOPTER]).hand([GLEEFUL_SABOTAGE]).mana_pool(mana![1, G]),
        P2.battlefield([CAPRICHROME]),
    ]);
    let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
    let [thopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
    let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
    let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: gleeful_back.into()
        }),
        "105.2c: the colourless Ornithopter shares no colour, so only one creature can pay"
    );
    assert!(!game.is_tapped(wolf));
    assert!(!game.is_tapped(thopter));
    assert_eq!(game.mana_pool(p1), mana![1, G]);
    Ok(())
}
